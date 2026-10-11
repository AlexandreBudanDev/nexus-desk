//! Calendar module: the events of a given day, from two kinds of sources:
//! calendars of a connected account (Google, Microsoft) and iCalendar (.ics) subscriptions.

mod ics;
mod remote;

use std::time::Duration;

use chrono::{Local, NaiveDate, Utc};
use reqwest::Url;
use rrule::Tz;
use rusqlite::Connection;
use serde::Serialize;
use tauri::State;

use crate::accounts::{self, Provider};
use crate::db::{new_id, now_ms, Db, Migration};
use crate::error::{AppError, AppResult};
use crate::secrets::Secrets;
use remote::{RemoteCalendar, RemoteEvent};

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
}, Migration {
    id: "calendar/0002_accounts",
    // source: 'ics' (subscription link in `url`) or a provider name (calendar `remote_id` of
    // the account `account_id`, whose events are cached as JSON in `events_json`).
    sql: "ALTER TABLE calendars ADD COLUMN source TEXT NOT NULL DEFAULT 'ics';
    ALTER TABLE calendars ADD COLUMN account_id TEXT;
    ALTER TABLE calendars ADD COLUMN remote_id TEXT;
    ALTER TABLE calendars ADD COLUMN enabled INTEGER NOT NULL DEFAULT 1;
    ALTER TABLE calendar_feeds ADD COLUMN events_json TEXT;",
}];

const MAX_NAME_LENGTH: usize = 60;
const MAX_FEED_BYTES: usize = 10 * 1024 * 1024;
const FETCH_TIMEOUT: Duration = Duration::from_secs(20);
const SOURCE_ICS: &str = "ics";
// Account calendars are cached from yesterday to two weeks ahead
const WINDOW_DAYS_BEFORE: i64 = 1;
const WINDOW_DAYS_AFTER: i64 = 14;
const DEFAULT_COLORS: [&str; 6] = ["#6366F1", "#22D3EE", "#10B981", "#F59E0B", "#F43F5E", "#A855F7"];
// Rows of an account that is still connected, or that belong to no account
const LIVE_ACCOUNT: &str =
    "(c.account_id IS NULL OR c.account_id IN (SELECT id FROM accounts WHERE deleted_at IS NULL))";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarInfo {
    pub id: String,
    pub name: String,
    pub color: String,
    /// `ics` or the provider of the account this calendar comes from
    pub source: String,
    pub account_id: Option<String>,
    pub enabled: bool,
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
    let mut stmt = conn.prepare(&format!(
        "SELECT c.id, c.name, c.color, c.url, f.fetched_at, f.last_error, c.source, c.account_id, c.enabled
         FROM calendars c
         LEFT JOIN calendar_feeds f ON f.calendar_id = c.id
         WHERE c.deleted_at IS NULL AND {LIVE_ACCOUNT}
         ORDER BY c.created_at, c.rowid"
    ))?;
    let calendars = stmt
        .query_map([], |row| {
            let url: String = row.get(3)?;
            Ok(CalendarInfo {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                source: row.get(6)?,
                account_id: row.get(7)?,
                enabled: row.get(8)?,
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

fn set_enabled(conn: &Connection, id: &str, enabled: bool) -> AppResult<()> {
    let changed = conn.execute(
        "UPDATE calendars SET enabled = ?2, updated_at = ?3 WHERE id = ?1 AND deleted_at IS NULL",
        (id, enabled, now_ms()),
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

/// Subscription links to download: `(calendar id, url)`.
fn sources(conn: &Connection) -> AppResult<Vec<(String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, url FROM calendars WHERE deleted_at IS NULL AND enabled = 1 AND source = 'ics'",
    )?;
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

fn store_events(conn: &Connection, calendar_id: &str, events: &[RemoteEvent]) -> AppResult<()> {
    let json = serde_json::to_string(events).map_err(|error| AppError::Fetch(error.to_string()))?;
    conn.execute(
        "INSERT INTO calendar_feeds (calendar_id, events_json, fetched_at, last_error) VALUES (?1, ?2, ?3, NULL)
         ON CONFLICT(calendar_id) DO UPDATE SET
            events_json = excluded.events_json, fetched_at = excluded.fetched_at, last_error = NULL",
        (calendar_id, json, now_ms()),
    )?;
    Ok(())
}

/// Aligns the local calendars of an account with the list returned by the provider.
fn reconcile(conn: &Connection, account_id: &str, provider: Provider, remote: &[RemoteCalendar]) -> AppResult<()> {
    let mut stmt = conn.prepare(
        "SELECT id, remote_id, name FROM calendars WHERE account_id = ?1 AND deleted_at IS NULL",
    )?;
    let local: Vec<(String, String, String)> = stmt
        .query_map([account_id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<Result<_, _>>()?;
    let now = now_ms();

    for (index, calendar) in remote.iter().enumerate() {
        match local.iter().find(|(_, remote_id, _)| *remote_id == calendar.remote_id) {
            Some((id, _, name)) if *name != calendar.name => {
                conn.execute(
                    "UPDATE calendars SET name = ?2, updated_at = ?3 WHERE id = ?1",
                    (id, &calendar.name, now),
                )?;
            }
            Some(_) => {}
            None => {
                let color = calendar
                    .color
                    .as_deref()
                    .and_then(|color| validate_color(color).ok())
                    .unwrap_or(DEFAULT_COLORS[index % DEFAULT_COLORS.len()]);
                conn.execute(
                    "INSERT INTO calendars (id, name, url, color, source, account_id, remote_id, enabled, created_at, updated_at)
                     VALUES (?1, ?2, '', ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
                    (new_id(), &calendar.name, color, provider.as_str(), account_id, &calendar.remote_id, calendar.selected, now),
                )?;
            }
        }
    }

    // Calendars that no longer exist on the provider side
    for (id, remote_id, _) in &local {
        if !remote.iter().any(|calendar| calendar.remote_id == *remote_id) {
            remove(conn, id)?;
        }
    }
    Ok(())
}

/// Calendars of a disconnected account are removed with it.
fn remove_orphans(conn: &Connection) -> AppResult<()> {
    let mut stmt = conn.prepare(
        "SELECT id FROM calendars
         WHERE deleted_at IS NULL AND account_id IS NOT NULL
           AND account_id NOT IN (SELECT id FROM accounts WHERE deleted_at IS NULL)",
    )?;
    let orphans: Vec<String> = stmt.query_map([], |row| row.get(0))?.collect::<Result<_, _>>()?;
    for id in orphans {
        remove(conn, &id)?;
    }
    Ok(())
}

fn events_for_day(conn: &Connection, day: NaiveDate, local: Tz) -> AppResult<Vec<CalendarEvent>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT c.id, c.name, c.color, c.source, f.ics, f.events_json
         FROM calendars c
         JOIN calendar_feeds f ON f.calendar_id = c.id
         WHERE c.deleted_at IS NULL AND c.enabled = 1 AND {LIVE_ACCOUNT}"
    ))?;
    type Row = (String, String, String, String, Option<String>, Option<String>);
    let feeds: Vec<Row> = stmt
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?))
        })?
        .collect::<Result<_, _>>()?;

    let day_start = ics::midnight_ms(day, local);
    let day_end = ics::midnight_ms(day + chrono::Duration::days(1), local);

    let mut events = Vec::new();
    for (calendar_id, calendar_name, color, source, feed, events_json) in &feeds {
        let occurrences: Vec<RemoteEvent> = if source == SOURCE_ICS {
            ics::occurrences_on(feed.as_deref().unwrap_or_default(), day, local)
                .into_iter()
                .map(|occurrence| RemoteEvent {
                    uid: occurrence.uid,
                    title: occurrence.title,
                    start_ms: occurrence.start_ms,
                    end_ms: occurrence.end_ms,
                    all_day: occurrence.all_day,
                    location: occurrence.location,
                    category: occurrence.category,
                })
                .collect()
        } else {
            let cached: Vec<RemoteEvent> = events_json
                .as_deref()
                .and_then(|json| serde_json::from_str(json).ok())
                .unwrap_or_default();
            cached
                .into_iter()
                .filter(|event| {
                    let overlaps = event.start_ms < day_end && event.end_ms > day_start;
                    let instantaneous = event.start_ms == event.end_ms
                        && event.start_ms >= day_start
                        && event.start_ms < day_end;
                    overlaps || instantaneous
                })
                .collect()
        };

        events.extend(occurrences.into_iter().map(|event| CalendarEvent {
            id: format!("{calendar_id}:{}:{}", event.uid, event.start_ms),
            calendar_id: calendar_id.clone(),
            calendar_name: calendar_name.clone(),
            color: color.clone(),
            title: event.title,
            start: event.start_ms,
            end: event.end_ms,
            all_day: event.all_day,
            location: event.location,
            category: event.category,
        }));
    }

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

/// Downloads the calendar list and the events of one connected account.
async fn sync_account(db: &Db, secrets: &Secrets, account_id: &str, provider: Provider) -> Result<(), String> {
    let token = accounts::access_token(db, secrets, account_id)
        .await
        .map_err(|error| error.to_string())?;

    let remote = remote::list_calendars(provider, &token).await?;
    reconcile(&db.conn(), account_id, provider, &remote).map_err(|error| error.to_string())?;

    let today = Local::now().date_naive();
    let window = |days: i64| {
        let ms = ics::midnight_ms(today + chrono::Duration::days(days), Tz::LOCAL);
        chrono::DateTime::<Utc>::from_timestamp_millis(ms).unwrap_or_default()
    };
    let (from, to) = (window(-WINDOW_DAYS_BEFORE), window(WINDOW_DAYS_AFTER + 1));

    // Bound first: a guard created in the `for` header would stay locked for the whole loop
    let calendars = account_calendars(&db.conn(), account_id, true).map_err(|error| error.to_string())?;
    for (calendar_id, remote_id) in calendars {
        match remote::list_events(provider, &token, &remote_id, from, to, Tz::LOCAL).await {
            Ok(events) => store_events(&db.conn(), &calendar_id, &events),
            Err(message) => store_feed(&db.conn(), &calendar_id, Err(&message)),
        }
        .map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// `(calendar id, remote id)` of the calendars of an account.
fn account_calendars(conn: &Connection, account_id: &str, enabled_only: bool) -> AppResult<Vec<(String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT id, remote_id FROM calendars
         WHERE account_id = ?1 AND deleted_at IS NULL AND (enabled = 1 OR ?2 = 0)",
    )?;
    let calendars = stmt
        .query_map((account_id, enabled_only), |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(calendars)
}

async fn refresh_all(db: &Db, secrets: &Secrets) -> AppResult<Vec<CalendarInfo>> {
    remove_orphans(&db.conn())?;

    let targets = sources(&db.conn())?;
    for (id, url) in targets {
        let result = match Url::parse(&url) {
            Ok(url) => fetch_ics(&url).await,
            Err(_) => Err("invalid link".to_string()),
        };
        store_feed(&db.conn(), &id, result.as_deref().map_err(String::as_str))?;
    }

    let connected = accounts::active(&db.conn())?;
    for (account_id, provider) in connected {
        if let Err(message) = sync_account(db, secrets, &account_id, provider).await {
            // The whole account failed (expired access, network): flag each of its calendars
            let calendars = account_calendars(&db.conn(), &account_id, false)?;
            for (calendar_id, _) in calendars {
                store_feed(&db.conn(), &calendar_id, Err(&message))?;
            }
        }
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

#[tauri::command(async)]
pub fn calendar_set_enabled(db: State<'_, Db>, id: String, enabled: bool) -> AppResult<()> {
    set_enabled(&db.conn(), &id, enabled)
}

#[tauri::command]
pub async fn calendar_refresh(db: State<'_, Db>, secrets: State<'_, Secrets>) -> AppResult<Vec<CalendarInfo>> {
    refresh_all(&db, &secrets).await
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
        Db::in_memory(&[accounts::MIGRATIONS, MIGRATIONS]).unwrap()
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

        let calendars = tauri::async_runtime::block_on(refresh_all(&db, &Secrets::in_memory())).unwrap();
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

    fn remote_calendar(remote_id: &str, name: &str, color: Option<&str>, selected: bool) -> RemoteCalendar {
        RemoteCalendar {
            remote_id: remote_id.into(),
            name: name.into(),
            color: color.map(str::to_string),
            selected,
        }
    }

    fn account(conn: &Connection, id: &str) {
        conn.execute(
            "INSERT INTO accounts (id, provider, email, created_at, updated_at) VALUES (?1, 'google', ?1, 1, 1)",
            [id],
        )
        .unwrap();
    }

    #[test]
    fn account_calendars_follow_the_provider_list() {
        let db = db();
        let conn = db.conn();
        account(&conn, "acc");

        reconcile(&conn, "acc", Provider::Google, &[
            remote_calendar("main", "Alex", Some("#9FE1E7"), true),
            remote_calendar("hidden", "Fêtes", Some("not-a-color"), false),
        ])
        .unwrap();
        let calendars = list(&conn).unwrap();
        assert_eq!(calendars.len(), 2);
        assert_eq!((calendars[0].source.as_str(), calendars[0].enabled), ("google", true));
        assert_eq!(calendars[0].color, "#9FE1E7");
        // Unusable provider color falls back to the palette; hidden calendars start disabled
        assert_eq!((calendars[1].color.as_str(), calendars[1].enabled), (DEFAULT_COLORS[1], false));

        // The user's choice survives a new sync, renames are applied, removed calendars go away
        set_enabled(&conn, &calendars[1].id, true).unwrap();
        reconcile(&conn, "acc", Provider::Google, &[remote_calendar("hidden", "Jours fériés", None, false)]).unwrap();
        let calendars = list(&conn).unwrap();
        assert_eq!(calendars.len(), 1);
        assert_eq!((calendars[0].name.as_str(), calendars[0].enabled), ("Jours fériés", true));
    }

    #[test]
    fn account_events_are_read_from_the_cache_for_the_requested_day() {
        let db = db();
        let conn = db.conn();
        account(&conn, "acc");
        reconcile(&conn, "acc", Provider::Microsoft, &[remote_calendar("r1", "Cours", None, true)]).unwrap();
        let calendar_id = list(&conn).unwrap()[0].id.clone();

        let at = |d: u32, h: u32| chrono::TimeZone::with_ymd_and_hms(&Utc, 2026, 10, d, h, 0, 0).unwrap().timestamp_millis();
        let event = |uid: &str, start: i64, end: i64, all_day: bool| RemoteEvent {
            uid: uid.into(),
            title: uid.into(),
            start_ms: start,
            end_ms: end,
            all_day,
            location: None,
            category: Some("Cours".into()),
        };
        store_events(&conn, &calendar_id, &[
            event("yesterday", at(11, 9), at(11, 10), false),
            event("today", at(12, 9), at(12, 10), false),
            event("all-day", at(12, 0), at(13, 0), true),
            event("tomorrow", at(13, 9), at(13, 10), false),
        ])
        .unwrap();

        let titles = |conn: &Connection| -> Vec<String> {
            events_for_day(conn, day(), Tz::UTC).unwrap().into_iter().map(|e| e.title).collect()
        };
        assert_eq!(titles(&conn), vec!["all-day", "today"]);

        set_enabled(&conn, &calendar_id, false).unwrap();
        assert!(titles(&conn).is_empty());
        set_enabled(&conn, &calendar_id, true).unwrap();

        // Disconnecting the account hides its calendars at once, then the next refresh removes them
        conn.execute("UPDATE accounts SET deleted_at = 1 WHERE id = 'acc'", []).unwrap();
        assert!(titles(&conn).is_empty());
        assert!(list(&conn).unwrap().is_empty());
        remove_orphans(&conn).unwrap();
        let remaining: i64 = conn
            .query_row("SELECT COUNT(*) FROM calendars WHERE deleted_at IS NULL", [], |row| row.get(0))
            .unwrap();
        assert_eq!(remaining, 0);
    }
}
