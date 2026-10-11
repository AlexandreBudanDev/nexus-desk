//! Calendar module: several iCalendar (.ics) subscriptions, and the events of a given day.

mod ics;

use std::time::Duration;

use chrono::NaiveDate;
use reqwest::Url;
use rrule::Tz;
use rusqlite::Connection;
use serde::Serialize;
use tauri::State;

use crate::db::{new_id, now_ms, Db, Migration};
use crate::error::{AppError, AppResult};

pub const MIGRATIONS: &[Migration] = &[Migration {
    id: "calendar/0001_init",
    // calendar_feeds is a local cache of the downloaded feed: it is rebuilt from the
    // network, never synced, and is the one table where rows are really deleted.
    sql: "CREATE TABLE calendars (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        url TEXT NOT NULL,
        color TEXT NOT NULL,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL,
        deleted_at INTEGER
    );
    CREATE TABLE calendar_feeds (
        calendar_id TEXT PRIMARY KEY,
        ics TEXT,
        fetched_at INTEGER,
        last_error TEXT
    );",
}];

const MAX_NAME_LENGTH: usize = 60;
const MAX_FEED_BYTES: usize = 10 * 1024 * 1024;
const FETCH_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarInfo {
    pub id: String,
    pub name: String,
    pub color: String,
    // Only the host is exposed: subscription links usually embed a private token
    pub host: String,
    pub fetched_at: Option<i64>,
    pub last_error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEvent {
    pub id: String,
    pub calendar_id: String,
    pub calendar_name: String,
    pub color: String,
    pub title: String,
    pub start: i64,
    pub end: i64,
    pub all_day: bool,
    pub location: Option<String>,
    pub category: Option<String>,
}

fn validate_name(name: &str) -> AppResult<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Invalid("calendar name is empty"));
    }
    if name.chars().count() > MAX_NAME_LENGTH {
        return Err(AppError::Invalid("calendar name is too long"));
    }
    Ok(name)
}

fn validate_color(color: &str) -> AppResult<&str> {
    let color = color.trim();
    let is_hex = color.len() == 7
        && color.starts_with('#')
        && color[1..].chars().all(|c| c.is_ascii_hexdigit());
    if !is_hex {
        return Err(AppError::Invalid("calendar color must be #rrggbb"));
    }
    Ok(color)
}

/// Accepts http(s) links and the `webcal://` scheme used by calendar "subscribe" links.
fn normalize_url(input: &str) -> AppResult<Url> {
    let input = input.trim();
    let rewritten = match input.get(..9) {
        Some(scheme) if scheme.eq_ignore_ascii_case("webcal://") => {
            format!("https://{}", &input[9..])
        }
        _ => input.to_string(),
    };
    let url = Url::parse(&rewritten).map_err(|_| AppError::Invalid("calendar link is not a valid URL"))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(AppError::Invalid("calendar link must be an http(s) URL"));
    }
    Ok(url)
}

fn host_of(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_string))
        .unwrap_or_default()
}

fn list(conn: &Connection) -> AppResult<Vec<CalendarInfo>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.color, c.url, f.fetched_at, f.last_error
         FROM calendars c
         LEFT JOIN calendar_feeds f ON f.calendar_id = c.id
         WHERE c.deleted_at IS NULL
         ORDER BY c.created_at, c.rowid",
    )?;
    let calendars = stmt
        .query_map([], |row| {
            let url: String = row.get(3)?;
            Ok(CalendarInfo {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                host: host_of(&url),
                fetched_at: row.get(4)?,
                last_error: row.get(5)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(calendars)
}

fn insert(conn: &Connection, name: &str, url: &Url, color: &str, ics: &str) -> AppResult<String> {
    let id = new_id();
    let now = now_ms();
    conn.execute(
        "INSERT INTO calendars (id, name, url, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        (&id, name, url.as_str(), color, now),
    )?;
    store_feed(conn, &id, Ok(ics))?;
    Ok(id)
}

fn update(conn: &Connection, id: &str, name: &str, color: &str) -> AppResult<()> {
    let changed = conn.execute(
        "UPDATE calendars SET name = ?2, color = ?3, updated_at = ?4 WHERE id = ?1 AND deleted_at IS NULL",
        (id, validate_name(name)?, validate_color(color)?, now_ms()),
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

fn remove(conn: &Connection, id: &str) -> AppResult<()> {
    let now = now_ms();
    let changed = conn.execute(
        "UPDATE calendars SET deleted_at = ?2, updated_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
        (id, now),
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    conn.execute("DELETE FROM calendar_feeds WHERE calendar_id = ?1", [id])?;
    Ok(())
}

fn sources(conn: &Connection) -> AppResult<Vec<(String, String)>> {
    let mut stmt = conn.prepare("SELECT id, url FROM calendars WHERE deleted_at IS NULL")?;
    let sources = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(sources)
}

/// Records the outcome of a download. A failure keeps the previous feed so the widget
/// still shows the last known events while offline.
fn store_feed(conn: &Connection, calendar_id: &str, result: Result<&str, &str>) -> AppResult<()> {
    match result {
        Ok(ics) => conn.execute(
            "INSERT INTO calendar_feeds (calendar_id, ics, fetched_at, last_error) VALUES (?1, ?2, ?3, NULL)
             ON CONFLICT(calendar_id) DO UPDATE SET
                ics = excluded.ics, fetched_at = excluded.fetched_at, last_error = NULL",
            (calendar_id, ics, now_ms()),
        )?,
        Err(message) => conn.execute(
            "INSERT INTO calendar_feeds (calendar_id, last_error) VALUES (?1, ?2)
             ON CONFLICT(calendar_id) DO UPDATE SET last_error = excluded.last_error",
            (calendar_id, message),
        )?,
    };
    Ok(())
}

fn events_for_day(conn: &Connection, day: NaiveDate, local: Tz) -> AppResult<Vec<CalendarEvent>> {
    let mut stmt = conn.prepare(
        "SELECT c.id, c.name, c.color, f.ics
         FROM calendars c
         JOIN calendar_feeds f ON f.calendar_id = c.id
         WHERE c.deleted_at IS NULL AND f.ics IS NOT NULL",
    )?;
    let feeds: Vec<(String, String, String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))?
        .collect::<Result<_, _>>()?;

    let mut events: Vec<CalendarEvent> = feeds
        .iter()
        .flat_map(|(calendar_id, calendar_name, color, feed)| {
            ics::occurrences_on(feed, day, local)
                .into_iter()
                .map(move |occurrence| CalendarEvent {
                    id: format!("{calendar_id}:{}:{}", occurrence.uid, occurrence.start_ms),
                    calendar_id: calendar_id.clone(),
                    calendar_name: calendar_name.clone(),
                    color: color.clone(),
                    title: occurrence.title,
                    start: occurrence.start_ms,
                    end: occurrence.end_ms,
                    all_day: occurrence.all_day,
                    location: occurrence.location,
                    category: occurrence.category,
                })
        })
        .collect();

    events.sort_by(|a, b| {
        b.all_day
            .cmp(&a.all_day)
            .then(a.start.cmp(&b.start))
            .then_with(|| a.title.cmp(&b.title))
    });
    Ok(events)
}

/// Downloads a feed. Errors are short messages that never contain the link itself.
async fn fetch_ics(url: &Url) -> Result<String, String> {
    let describe = |error: reqwest::Error| {
        if error.is_timeout() {
            "timeout".to_string()
        } else if error.is_connect() {
            "connection failed".to_string()
        } else {
            error.without_url().to_string()
        }
    };

    let client = reqwest::Client::builder()
        .timeout(FETCH_TIMEOUT)
        .user_agent(concat!("NexusDesk/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(describe)?;
    let mut response = client.get(url.clone()).send().await.map_err(describe)?;
    if !response.status().is_success() {
        return Err(format!("server answered {}", response.status().as_u16()));
    }

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(describe)? {
        if body.len() + chunk.len() > MAX_FEED_BYTES {
            return Err("feed is too large".to_string());
        }
        body.extend_from_slice(&chunk);
    }

    let text = String::from_utf8_lossy(&body).into_owned();
    if !ics::is_calendar(&text) {
        return Err("not an iCalendar feed".to_string());
    }
    Ok(text)
}

async fn add(db: &Db, name: &str, url: &str, color: &str) -> AppResult<CalendarInfo> {
    let name = validate_name(name)?;
    let color = validate_color(color)?;
    let url = normalize_url(url)?;

    // Checked before saving: a link that cannot be read is refused right in the form
    let feed = fetch_ics(&url).await.map_err(AppError::Fetch)?;

    let conn = db.conn();
    let id = insert(&conn, name, &url, color, &feed)?;
    list(&conn)?
        .into_iter()
        .find(|calendar| calendar.id == id)
        .ok_or(AppError::NotFound)
}

async fn refresh_all(db: &Db) -> AppResult<Vec<CalendarInfo>> {
    let targets = sources(&db.conn())?;
    for (id, url) in targets {
        let result = match Url::parse(&url) {
            Ok(url) => fetch_ics(&url).await,
            Err(_) => Err("invalid link".to_string()),
        };
        store_feed(&db.conn(), &id, result.as_deref().map_err(String::as_str))?;
    }
    list(&db.conn())
}

#[tauri::command(async)]
pub fn calendar_list(db: State<'_, Db>) -> AppResult<Vec<CalendarInfo>> {
    list(&db.conn())
}

#[tauri::command]
pub async fn calendar_add(
    db: State<'_, Db>,
    name: String,
    url: String,
    color: String,
) -> AppResult<CalendarInfo> {
    add(&db, &name, &url, &color).await
}

#[tauri::command(async)]
pub fn calendar_update(db: State<'_, Db>, id: String, name: String, color: String) -> AppResult<()> {
    update(&db.conn(), &id, &name, &color)
}

#[tauri::command(async)]
pub fn calendar_remove(db: State<'_, Db>, id: String) -> AppResult<()> {
    remove(&db.conn(), &id)
}

#[tauri::command]
pub async fn calendar_refresh(db: State<'_, Db>) -> AppResult<Vec<CalendarInfo>> {
    refresh_all(&db).await
}

/// `date` is the local day to display, as `YYYY-MM-DD`.
#[tauri::command(async)]
pub fn calendar_events(db: State<'_, Db>, date: String) -> AppResult<Vec<CalendarEvent>> {
    let day = NaiveDate::parse_from_str(&date, "%Y-%m-%d")
        .map_err(|_| AppError::Invalid("date must be YYYY-MM-DD"))?;
    events_for_day(&db.conn(), day, Tz::LOCAL)
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use super::*;

    const FEED: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\n\
        BEGIN:VEVENT\r\nUID:one\r\nSUMMARY:Daily\r\nDTSTART:20261012T080000Z\r\nDTEND:20261012T083000Z\r\nEND:VEVENT\r\n\
        END:VCALENDAR\r\n";

    /// Serves `body` to the next `requests` HTTP requests and returns the base URL.
    fn serve(status: &'static str, body: &'static str, requests: usize) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(requests) {
                let mut stream = stream.unwrap();
                let mut buffer = [0u8; 2048];
                let _ = stream.read(&mut buffer);
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: text/calendar\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        format!("http://{address}")
    }

    fn db() -> Db {
        Db::in_memory(&[MIGRATIONS]).unwrap()
    }

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 10, 12).unwrap()
    }

    #[test]
    fn links_are_normalized_and_validated() {
        assert_eq!(
            normalize_url(" webcal://example.com/a.ics ").unwrap().as_str(),
            "https://example.com/a.ics"
        );
        assert!(normalize_url("https://example.com/cal.ics?token=1").is_ok());
        assert!(normalize_url("file:///etc/passwd").is_err());
        assert!(normalize_url("ftp://example.com/a.ics").is_err());
        assert!(normalize_url("not a link").is_err());

        assert!(validate_color("#22D3EE").is_ok());
        assert!(validate_color("red").is_err());
        assert!(validate_name("   ").is_err());
        assert!(validate_name(&"x".repeat(61)).is_err());
    }

    #[test]
    fn add_downloads_the_feed_and_exposes_only_the_host() {
        let db = db();
        let base = serve("200 OK", FEED, 1);

        let calendar = tauri::async_runtime::block_on(add(
            &db,
            " Travail ",
            &format!("{base}/private-token/basic.ics"),
            "#6366F1",
        ))
        .unwrap();

        assert_eq!(calendar.name, "Travail");
        assert_eq!(calendar.host, "127.0.0.1");
        assert!(calendar.fetched_at.is_some());
        assert!(calendar.last_error.is_none());

        let events = events_for_day(&db.conn(), day(), Tz::UTC).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].title, "Daily");
        assert_eq!(events[0].calendar_name, "Travail");
        assert_eq!(events[0].color, "#6366F1");
    }

    #[test]
    fn add_refuses_links_that_are_not_calendars() {
        let db = db();

        let html = serve("200 OK", "<html>Sign in</html>", 1);
        let result = tauri::async_runtime::block_on(add(&db, "Web", &html, "#6366F1"));
        assert!(matches!(result, Err(AppError::Fetch(_))));

        let missing = serve("404 Not Found", "", 1);
        let result = tauri::async_runtime::block_on(add(&db, "Absent", &missing, "#6366F1"));
        assert!(matches!(result, Err(AppError::Fetch(message)) if message.contains("404")));

        assert!(list(&db.conn()).unwrap().is_empty());
    }

    #[test]
    fn failed_refresh_keeps_the_previous_events() {
        let db = db();
        // One request for `add`; the server is gone when the refresh happens
        let base = serve("200 OK", FEED, 1);
        let secret = format!("{base}/secret-token.ics");
        tauri::async_runtime::block_on(add(&db, "Perso", &secret, "#10B981")).unwrap();

        let calendars = tauri::async_runtime::block_on(refresh_all(&db)).unwrap();
        let error = calendars[0].last_error.clone().unwrap();
        assert!(!error.contains("secret-token"), "the link must not leak: {error}");
        assert!(calendars[0].fetched_at.is_some());

        assert_eq!(events_for_day(&db.conn(), day(), Tz::UTC).unwrap().len(), 1);
    }

    #[test]
    fn update_and_soft_delete() {
        let db = db();
        let conn = db.conn();
        let url = normalize_url("https://example.com/a.ics").unwrap();
        let id = insert(&conn, "Avant", &url, "#6366F1", FEED).unwrap();

        update(&conn, &id, "Après", "#F43F5E").unwrap();
        let calendars = list(&conn).unwrap();
        assert_eq!((calendars[0].name.as_str(), calendars[0].color.as_str()), ("Après", "#F43F5E"));
        assert!(update(&conn, &id, "", "#F43F5E").is_err());

        remove(&conn, &id).unwrap();
        assert!(list(&conn).unwrap().is_empty());
        assert!(events_for_day(&conn, day(), Tz::UTC).unwrap().is_empty());
        assert!(matches!(remove(&conn, &id), Err(AppError::NotFound)));

        // The calendar row is kept for a future sync, its cached feed is dropped
        let rows: (i64, i64) = conn
            .query_row(
                "SELECT (SELECT COUNT(*) FROM calendars), (SELECT COUNT(*) FROM calendar_feeds)",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(rows, (1, 0));
    }
}
