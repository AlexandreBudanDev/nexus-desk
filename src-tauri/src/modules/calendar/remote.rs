//! Calendars and events read from a connected account (Google Calendar, Microsoft Graph).
//! Both services expand recurring events themselves, so each event is a plain time range.

use std::time::Duration;

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use reqwest::Url;
use rrule::Tz;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::ics::midnight_ms;
use crate::accounts::Provider;

const HTTP_TIMEOUT: Duration = Duration::from_secs(20);
// Safety net against an endless pagination loop
const MAX_PAGES: usize = 10;

#[derive(Debug, Clone, PartialEq)]
pub struct RemoteCalendar {
    pub remote_id: String,
    pub name: String,
    pub color: Option<String>,
    /// Whether the user displays this calendar in the provider's own app
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteEvent {
    pub uid: String,
    pub title: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub all_day: bool,
    pub location: Option<String>,
    pub category: Option<String>,
}

fn text(value: &Value, field: &str) -> Option<String> {
    value
        .get(field)?
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn title(value: Option<String>) -> String {
    value.unwrap_or_else(|| "(Sans titre)".to_string())
}

fn google_calendars(page: &Value) -> Vec<RemoteCalendar> {
    let items = page.get("items").and_then(Value::as_array);
    items
        .into_iter()
        .flatten()
        .filter_map(|item| {
            Some(RemoteCalendar {
                remote_id: text(item, "id")?,
                name: text(item, "summaryOverride").or_else(|| text(item, "summary"))?,
                color: text(item, "backgroundColor"),
                selected: item.get("selected").and_then(Value::as_bool).unwrap_or(false),
            })
        })
        .collect()
}

fn google_events(page: &Value, local: Tz) -> Vec<RemoteEvent> {
    let items = page.get("items").and_then(Value::as_array);
    items
        .into_iter()
        .flatten()
        .filter_map(|item| {
            if item.get("status").and_then(Value::as_str) == Some("cancelled") {
                return None;
            }
            let event_type = item.get("eventType").and_then(Value::as_str).unwrap_or("default");
            // A working location is a status of the day, not something to attend
            if event_type == "workingLocation" {
                return None;
            }

            let (start, end) = (item.get("start")?, item.get("end")?);
            let (start_ms, end_ms, all_day) = match (text(start, "date"), text(end, "date")) {
                (Some(first), Some(last)) => {
                    let first = NaiveDate::parse_from_str(&first, "%Y-%m-%d").ok()?;
                    let last = NaiveDate::parse_from_str(&last, "%Y-%m-%d").ok()?;
                    (midnight_ms(first, local), midnight_ms(last, local), true)
                }
                _ => {
                    let parse = |side: &Value| {
                        let stamp = text(side, "dateTime")?;
                        Some(DateTime::parse_from_rfc3339(&stamp).ok()?.timestamp_millis())
                    };
                    (parse(start)?, parse(end)?, false)
                }
            };

            Some(RemoteEvent {
                uid: text(item, "id")?,
                title: title(text(item, "summary")),
                start_ms,
                end_ms,
                all_day,
                location: text(item, "location"),
                category: match event_type {
                    "outOfOffice" => Some("Absence".to_string()),
                    "focusTime" => Some("Concentration".to_string()),
                    "birthday" => Some("Anniversaire".to_string()),
                    _ => None,
                },
            })
        })
        .collect()
}

fn microsoft_calendars(page: &Value) -> Vec<RemoteCalendar> {
    let items = page.get("value").and_then(Value::as_array);
    items
        .into_iter()
        .flatten()
        .filter_map(|item| {
            Some(RemoteCalendar {
                remote_id: text(item, "id")?,
                name: text(item, "name")?,
                color: text(item, "hexColor"),
                selected: true,
            })
        })
        .collect()
}

/// Graph is asked for UTC times (`Prefer: outlook.timezone="UTC"`), sent without an offset.
fn microsoft_events(page: &Value, local: Tz) -> Vec<RemoteEvent> {
    let items = page.get("value").and_then(Value::as_array);
    items
        .into_iter()
        .flatten()
        .filter_map(|item| {
            if item.get("isCancelled").and_then(Value::as_bool) == Some(true) {
                return None;
            }
            let all_day = item.get("isAllDay").and_then(Value::as_bool).unwrap_or(false);
            let parse = |field: &str| {
                let stamp = text(item.get(field)?, "dateTime")?;
                let naive = NaiveDateTime::parse_from_str(&stamp, "%Y-%m-%dT%H:%M:%S%.f").ok()?;
                Some(if all_day {
                    // An all-day event is a pair of dates, whatever the timezone label says
                    midnight_ms(naive.date(), local)
                } else {
                    naive.and_utc().timestamp_millis()
                })
            };

            Some(RemoteEvent {
                uid: text(item, "id")?,
                title: title(text(item, "subject")),
                start_ms: parse("start")?,
                end_ms: parse("end")?,
                all_day,
                location: item.get("location").and_then(|location| text(location, "displayName")),
                category: item
                    .get("categories")
                    .and_then(Value::as_array)
                    .and_then(|categories| categories.iter().filter_map(Value::as_str).next())
                    .map(str::to_string),
            })
        })
        .collect()
}

async fn get_json(url: Url, token: &str, provider: Provider) -> Result<Value, String> {
    let describe = |error: reqwest::Error| {
        if error.is_timeout() {
            "timeout".to_string()
        } else if error.is_connect() {
            "connection failed".to_string()
        } else {
            error.without_url().to_string()
        }
    };

    let client = reqwest::Client::builder().timeout(HTTP_TIMEOUT).build().map_err(describe)?;
    let mut request = client.get(url).bearer_auth(token);
    if provider == Provider::Microsoft {
        request = request.header("Prefer", "outlook.timezone=\"UTC\"");
    }
    let response = request.send().await.map_err(describe)?;
    if !response.status().is_success() {
        return Err(format!("server answered {}", response.status().as_u16()));
    }
    response.json().await.map_err(describe)
}

fn url(base: &str, segments: &[&str], query: &[(&str, &str)]) -> Result<Url, String> {
    let mut url = Url::parse(base).map_err(|_| "invalid API URL".to_string())?;
    url.path_segments_mut()
        .map_err(|_| "invalid API URL".to_string())?
        .extend(segments);
    url.query_pairs_mut().extend_pairs(query);
    Ok(url)
}

pub async fn list_calendars(provider: Provider, token: &str) -> Result<Vec<RemoteCalendar>, String> {
    let mut calendars = Vec::new();
    match provider {
        Provider::Google => {
            let mut page_token: Option<String> = None;
            for _ in 0..MAX_PAGES {
                let mut query = vec![("maxResults", "250")];
                if let Some(token) = page_token.as_deref() {
                    query.push(("pageToken", token));
                }
                let endpoint = url("https://www.googleapis.com/calendar/v3", &["users", "me", "calendarList"], &query)?;
                let page = get_json(endpoint, token, provider).await?;
                calendars.extend(google_calendars(&page));
                page_token = text(&page, "nextPageToken");
                if page_token.is_none() {
                    break;
                }
            }
        }
        Provider::Microsoft => {
            let mut next = Some(url("https://graph.microsoft.com/v1.0", &["me", "calendars"], &[("$top", "100")])?);
            for _ in 0..MAX_PAGES {
                let Some(endpoint) = next.take() else { break };
                let page = get_json(endpoint, token, provider).await?;
                calendars.extend(microsoft_calendars(&page));
                next = text(&page, "@odata.nextLink").and_then(|link| Url::parse(&link).ok());
            }
        }
    }
    Ok(calendars)
}

pub async fn list_events(
    provider: Provider,
    token: &str,
    remote_id: &str,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    local: Tz,
) -> Result<Vec<RemoteEvent>, String> {
    let from = from.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let to = to.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let mut events = Vec::new();

    match provider {
        Provider::Google => {
            let mut page_token: Option<String> = None;
            for _ in 0..MAX_PAGES {
                let mut query = vec![
                    ("singleEvents", "true"),
                    ("orderBy", "startTime"),
                    ("maxResults", "250"),
                    ("timeMin", from.as_str()),
                    ("timeMax", to.as_str()),
                ];
                if let Some(token) = page_token.as_deref() {
                    query.push(("pageToken", token));
                }
                let endpoint = url("https://www.googleapis.com/calendar/v3", &["calendars", remote_id, "events"], &query)?;
                let page = get_json(endpoint, token, provider).await?;
                events.extend(google_events(&page, local));
                page_token = text(&page, "nextPageToken");
                if page_token.is_none() {
                    break;
                }
            }
        }
        Provider::Microsoft => {
            let query = [
                ("startDateTime", from.as_str()),
                ("endDateTime", to.as_str()),
                ("$top", "200"),
                ("$select", "id,subject,start,end,isAllDay,isCancelled,location,categories"),
            ];
            let mut next = Some(url("https://graph.microsoft.com/v1.0", &["me", "calendars", remote_id, "calendarView"], &query)?);
            for _ in 0..MAX_PAGES {
                let Some(endpoint) = next.take() else { break };
                let page = get_json(endpoint, token, provider).await?;
                events.extend(microsoft_events(&page, local));
                next = text(&page, "@odata.nextLink").and_then(|link| Url::parse(&link).ok());
            }
        }
    }
    Ok(events)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use serde_json::json;

    use super::*;

    const PARIS: Tz = Tz::Europe__Paris;

    fn paris_ms(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> i64 {
        PARIS.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap().timestamp_millis()
    }

    #[test]
    fn google_calendar_list() {
        let page = json!({ "items": [
            { "id": "primary@example.com", "summary": "Alex", "backgroundColor": "#9fe1e7", "selected": true, "primary": true },
            { "id": "team", "summary": "Équipe", "summaryOverride": "Boulot", "backgroundColor": "#f83a22" },
            { "summary": "Sans identifiant" }
        ]});
        let calendars = google_calendars(&page);

        assert_eq!(calendars.len(), 2);
        assert_eq!(calendars[0].remote_id, "primary@example.com");
        assert!(calendars[0].selected);
        // The user's own label wins, and hidden calendars are imported unselected
        assert_eq!(calendars[1].name, "Boulot");
        assert!(!calendars[1].selected);
    }

    #[test]
    fn google_event_kinds() {
        let page = json!({ "items": [
            { "id": "1", "summary": "Réunion", "location": "Salle A",
              "start": { "dateTime": "2026-10-12T10:00:00+02:00" }, "end": { "dateTime": "2026-10-12T11:00:00+02:00" } },
            { "id": "2", "summary": "Congé", "eventType": "outOfOffice",
              "start": { "date": "2026-10-12" }, "end": { "date": "2026-10-14" } },
            { "id": "3", "status": "cancelled",
              "start": { "dateTime": "2026-10-12T12:00:00Z" }, "end": { "dateTime": "2026-10-12T13:00:00Z" } },
            { "id": "4", "eventType": "workingLocation",
              "start": { "date": "2026-10-12" }, "end": { "date": "2026-10-13" } },
            { "id": "5", "start": { "dateTime": "2026-10-12T15:00:00Z" }, "end": { "dateTime": "2026-10-12T15:30:00Z" } }
        ]});
        let events = google_events(&page, PARIS);

        assert_eq!(events.iter().map(|e| e.uid.as_str()).collect::<Vec<_>>(), vec!["1", "2", "5"]);
        assert_eq!(events[0].start_ms, paris_ms(2026, 10, 12, 10, 0));
        assert_eq!(events[0].location.as_deref(), Some("Salle A"));
        assert!(events[1].all_day);
        assert_eq!((events[1].start_ms, events[1].end_ms), (paris_ms(2026, 10, 12, 0, 0), paris_ms(2026, 10, 14, 0, 0)));
        assert_eq!(events[1].category.as_deref(), Some("Absence"));
        assert_eq!(events[2].title, "(Sans titre)");
    }

    #[test]
    fn microsoft_calendars_and_events() {
        let calendars = microsoft_calendars(&json!({ "value": [
            { "id": "AAA=", "name": "Calendrier", "hexColor": "" },
            { "id": "BBB=", "name": "Cours", "hexColor": "#00a2ad" }
        ]}));
        assert_eq!(calendars[0].color, None);
        assert_eq!(calendars[1].color.as_deref(), Some("#00a2ad"));

        let page = json!({ "value": [
            { "id": "e1", "subject": "Cours de réseau", "isAllDay": false, "categories": ["Cours", "Ynov"],
              "start": { "dateTime": "2026-10-12T08:00:00.0000000", "timeZone": "UTC" },
              "end": { "dateTime": "2026-10-12T10:00:00.0000000", "timeZone": "UTC" },
              "location": { "displayName": "B204" } },
            { "id": "e2", "subject": "Vacances", "isAllDay": true, "categories": [],
              "start": { "dateTime": "2026-10-12T00:00:00.0000000", "timeZone": "UTC" },
              "end": { "dateTime": "2026-10-13T00:00:00.0000000", "timeZone": "UTC" },
              "location": { "displayName": "" } },
            { "id": "e3", "subject": "Annulé", "isCancelled": true,
              "start": { "dateTime": "2026-10-12T08:00:00.0000000" }, "end": { "dateTime": "2026-10-12T09:00:00.0000000" } }
        ]});
        let events = microsoft_events(&page, PARIS);

        assert_eq!(events.len(), 2);
        // 08:00 UTC is 10:00 in Paris
        assert_eq!(events[0].start_ms, paris_ms(2026, 10, 12, 10, 0));
        assert_eq!(events[0].category.as_deref(), Some("Cours"));
        assert_eq!(events[0].location.as_deref(), Some("B204"));
        // All-day events keep their dates in the local timezone
        assert_eq!((events[1].start_ms, events[1].end_ms), (paris_ms(2026, 10, 12, 0, 0), paris_ms(2026, 10, 13, 0, 0)));
        assert_eq!(events[1].location, None);
    }

    #[test]
    fn calendar_ids_are_escaped_in_urls() {
        let endpoint = url("https://www.googleapis.com/calendar/v3", &["calendars", "fr.french#holiday@group.v.calendar.google.com", "events"], &[("a", "b c")]).unwrap();
        assert_eq!(
            endpoint.as_str(),
            "https://www.googleapis.com/calendar/v3/calendars/fr.french%23holiday@group.v.calendar.google.com/events?a=b+c"
        );
    }
}
