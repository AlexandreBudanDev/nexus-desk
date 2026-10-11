//! Connected accounts (Google, Microsoft): shared by every module that reads a provider API.
//!
//! This is infrastructure, not a feature module: modules ask for a valid access token with
//! [`access_token`] and never see refresh tokens or client credentials.

pub mod oauth;

use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::db::{new_id, now_ms, Db, Migration};
use crate::error::{AppError, AppResult};
use crate::secrets::Secrets;
use oauth::{Client, Endpoints, RefreshError, Tokens};

pub const MIGRATIONS: &[Migration] = &[Migration {
    id: "accounts/0001_init",
    sql: "CREATE TABLE accounts (
        id TEXT PRIMARY KEY,
        provider TEXT NOT NULL,
        email TEXT NOT NULL,
        needs_reconnect INTEGER NOT NULL DEFAULT 0,
        created_at INTEGER NOT NULL,
        updated_at INTEGER NOT NULL,
        deleted_at INTEGER
    );",
}];

const CONNECT_TIMEOUT: Duration = Duration::from_secs(300);
// Refresh a little early so a token cannot expire in the middle of a request
const EXPIRY_MARGIN_MS: i64 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Google,
    Microsoft,
}

impl Provider {
    pub const ALL: [Provider; 2] = [Provider::Google, Provider::Microsoft];
    /// Providers shown in the interface. Microsoft sign-in is implemented but not offered:
    /// registering the application was too cumbersome, its calendars go through iCal links.
    const OFFERED: [Provider; 1] = [Provider::Google];

    pub fn as_str(self) -> &'static str {
        match self {
            Provider::Google => "google",
            Provider::Microsoft => "microsoft",
        }
    }

    pub fn parse(value: &str) -> AppResult<Self> {
        Self::ALL
            .into_iter()
            .find(|provider| provider.as_str() == value)
            .ok_or(AppError::Invalid("unknown provider"))
    }

    fn label(self) -> &'static str {
        match self {
            Provider::Google => "Google",
            Provider::Microsoft => "Microsoft",
        }
    }

    fn needs_secret(self) -> bool {
        matches!(self, Provider::Google)
    }

    fn endpoints(self) -> Endpoints {
        match self {
            Provider::Google => Endpoints {
                auth_url: "https://accounts.google.com/o/oauth2/v2/auth".into(),
                token_url: "https://oauth2.googleapis.com/token".into(),
                redirect_host: "127.0.0.1",
                scopes: "openid email https://www.googleapis.com/auth/calendar.readonly",
                // offline + consent: Google only returns a refresh token on an explicit consent.
                // select_account: always offer the account chooser, to add a second account
                extra_auth_params: &[("access_type", "offline"), ("prompt", "select_account consent")],
            },
            Provider::Microsoft => Endpoints {
                auth_url: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize".into(),
                token_url: "https://login.microsoftonline.com/common/oauth2/v2.0/token".into(),
                redirect_host: "localhost",
                scopes: "offline_access User.Read Calendars.Read",
                extra_auth_params: &[("prompt", "select_account")],
            },
        }
    }

    fn identity_url(self) -> &'static str {
        match self {
            Provider::Google => "https://openidconnect.googleapis.com/v1/userinfo",
            Provider::Microsoft => "https://graph.microsoft.com/v1.0/me",
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub configured: bool,
    pub needs_secret: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountInfo {
    pub id: String,
    pub provider: String,
    pub email: String,
    pub needs_reconnect: bool,
}

/// Tracks the single browser sign-in that can be pending at a time.
#[derive(Default)]
pub struct ConnectState {
    in_progress: AtomicBool,
    cancelled: Arc<AtomicBool>,
}

struct InProgress<'a>(&'a AtomicBool);

impl Drop for InProgress<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn client_key(provider: Provider) -> String {
    format!("oauth-client:{}", provider.as_str())
}

fn tokens_key(account_id: &str) -> String {
    format!("account-tokens:{account_id}")
}

fn load_client(secrets: &Secrets, provider: Provider) -> AppResult<Option<Client>> {
    Ok(secrets
        .get(&client_key(provider))?
        .and_then(|json| serde_json::from_str(&json).ok()))
}

fn save_client(secrets: &Secrets, provider: Provider, id: &str, secret: Option<&str>) -> AppResult<()> {
    let id = id.trim();
    let secret = secret.map(str::trim).filter(|secret| !secret.is_empty());
    if id.is_empty() {
        return Err(AppError::Invalid("client id is empty"));
    }
    if provider.needs_secret() && secret.is_none() {
        return Err(AppError::Invalid("client secret is required for this provider"));
    }
    let client = Client {
        id: id.to_string(),
        secret: secret.map(str::to_string),
    };
    let json = serde_json::to_string(&client).map_err(|error| AppError::Secret(error.to_string()))?;
    secrets.set(&client_key(provider), &json)
}

fn load_tokens(secrets: &Secrets, account_id: &str) -> AppResult<Option<Tokens>> {
    Ok(secrets
        .get(&tokens_key(account_id))?
        .and_then(|json| serde_json::from_str(&json).ok()))
}

fn save_tokens(secrets: &Secrets, account_id: &str, tokens: &Tokens) -> AppResult<()> {
    let json = serde_json::to_string(tokens).map_err(|error| AppError::Secret(error.to_string()))?;
    secrets.set(&tokens_key(account_id), &json)
}

fn list(conn: &Connection) -> AppResult<Vec<AccountInfo>> {
    let mut stmt = conn.prepare(
        "SELECT id, provider, email, needs_reconnect FROM accounts
         WHERE deleted_at IS NULL ORDER BY created_at, rowid",
    )?;
    let accounts = stmt
        .query_map([], |row| {
            Ok(AccountInfo {
                id: row.get(0)?,
                provider: row.get(1)?,
                email: row.get(2)?,
                needs_reconnect: row.get(3)?,
            })
        })?
        .collect::<Result<_, _>>()?;
    Ok(accounts)
}

/// Accounts that modules should sync, with their provider.
pub fn active(conn: &Connection) -> AppResult<Vec<(String, Provider)>> {
    Ok(list(conn)?
        .into_iter()
        .filter_map(|account| Some((account.id, Provider::parse(&account.provider).ok()?)))
        .collect())
}

/// Creates the account, or reuses the existing one when the same address connects again.
fn upsert(conn: &Connection, provider: Provider, email: &str) -> AppResult<String> {
    let existing: Option<String> = conn
        .query_row(
            "SELECT id FROM accounts WHERE provider = ?1 AND lower(email) = lower(?2) AND deleted_at IS NULL",
            (provider.as_str(), email),
            |row| row.get(0),
        )
        .optional()?;

    let now = now_ms();
    match existing {
        Some(id) => {
            conn.execute(
                "UPDATE accounts SET needs_reconnect = 0, updated_at = ?2 WHERE id = ?1",
                (&id, now),
            )?;
            Ok(id)
        }
        None => {
            let id = new_id();
            conn.execute(
                "INSERT INTO accounts (id, provider, email, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
                (&id, provider.as_str(), email, now),
            )?;
            Ok(id)
        }
    }
}

fn set_needs_reconnect(conn: &Connection, account_id: &str, needs_reconnect: bool) -> AppResult<()> {
    conn.execute(
        "UPDATE accounts SET needs_reconnect = ?2, updated_at = ?3 WHERE id = ?1 AND needs_reconnect != ?2",
        (account_id, needs_reconnect, now_ms()),
    )?;
    Ok(())
}

fn remove(conn: &Connection, secrets: &Secrets, account_id: &str) -> AppResult<()> {
    let now = now_ms();
    let changed = conn.execute(
        "UPDATE accounts SET deleted_at = ?2, updated_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
        (account_id, now),
    )?;
    if changed == 0 {
        return Err(AppError::NotFound);
    }
    secrets.delete(&tokens_key(account_id))
}

/// A valid access token for `account_id`, refreshed when needed.
pub async fn access_token(db: &Db, secrets: &Secrets, account_id: &str) -> AppResult<String> {
    let provider: String = db
        .conn()
        .query_row(
            "SELECT provider FROM accounts WHERE id = ?1 AND deleted_at IS NULL",
            [account_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(AppError::NotFound)?;
    let provider = Provider::parse(&provider)?;
    refreshed_token(db, secrets, account_id, provider, &provider.endpoints()).await
}

async fn refreshed_token(
    db: &Db,
    secrets: &Secrets,
    account_id: &str,
    provider: Provider,
    endpoints: &Endpoints,
) -> AppResult<String> {
    let reconnect = || {
        set_needs_reconnect(&db.conn(), account_id, true)?;
        Err(AppError::Auth("reconnect required".into()))
    };

    let Some(tokens) = load_tokens(secrets, account_id)? else {
        return reconnect();
    };
    if tokens.expires_at - EXPIRY_MARGIN_MS > now_ms() {
        return Ok(tokens.access_token);
    }
    let Some(refresh_token) = tokens.refresh_token else {
        return reconnect();
    };
    let client = load_client(secrets, provider)?.ok_or(AppError::NotConfigured)?;

    match oauth::refresh(endpoints, &client, &refresh_token).await {
        Ok(mut fresh) => {
            // Providers usually omit the refresh token here: keep the one we have
            fresh.refresh_token = fresh.refresh_token.or(Some(refresh_token));
            save_tokens(secrets, account_id, &fresh)?;
            set_needs_reconnect(&db.conn(), account_id, false)?;
            Ok(fresh.access_token)
        }
        Err(RefreshError::Revoked) => reconnect(),
        // Network trouble: the account itself is still fine
        Err(RefreshError::Other(message)) => Err(AppError::Fetch(message)),
    }
}

async fn fetch_email(provider: Provider, access_token: &str) -> AppResult<String> {
    let describe = |error: reqwest::Error| AppError::Auth(error.without_url().to_string());

    let identity: serde_json::Value = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(describe)?
        .get(provider.identity_url())
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(describe)?
        .error_for_status()
        .map_err(describe)?
        .json()
        .await
        .map_err(describe)?;

    email_from_identity(provider, &identity).ok_or_else(|| AppError::Auth("account has no email address".into()))
}

fn email_from_identity(provider: Provider, identity: &serde_json::Value) -> Option<String> {
    let fields: &[&str] = match provider {
        Provider::Google => &["email"],
        // Personal accounts have no `mail`; the principal name is then the address
        Provider::Microsoft => &["mail", "userPrincipalName"],
    };
    fields
        .iter()
        .filter_map(|field| identity.get(field)?.as_str())
        .map(str::trim)
        .find(|value| !value.is_empty())
        .map(str::to_string)
}

#[tauri::command(async)]
pub fn account_providers(secrets: State<'_, Secrets>) -> AppResult<Vec<ProviderInfo>> {
    Provider::OFFERED
        .into_iter()
        .map(|provider| {
            Ok(ProviderInfo {
                id: provider.as_str(),
                name: provider.label(),
                configured: load_client(&secrets, provider)?.is_some(),
                needs_secret: provider.needs_secret(),
            })
        })
        .collect()
}

#[tauri::command(async)]
pub fn account_configure_provider(
    secrets: State<'_, Secrets>,
    provider: String,
    client_id: String,
    client_secret: Option<String>,
) -> AppResult<()> {
    save_client(&secrets, Provider::parse(&provider)?, &client_id, client_secret.as_deref())
}

#[tauri::command(async)]
pub fn account_list(db: State<'_, Db>) -> AppResult<Vec<AccountInfo>> {
    list(&db.conn())
}

/// Opens the provider's sign-in page in the browser and waits for the user to come back.
#[tauri::command]
pub async fn account_connect(
    app: AppHandle,
    db: State<'_, Db>,
    secrets: State<'_, Secrets>,
    state: State<'_, ConnectState>,
    provider: String,
) -> AppResult<AccountInfo> {
    let provider = Provider::parse(&provider)?;
    let endpoints = provider.endpoints();
    let client = load_client(&secrets, provider)?.ok_or(AppError::NotConfigured)?;

    if state.in_progress.swap(true, Ordering::SeqCst) {
        return Err(AppError::Invalid("a connection is already in progress"));
    }
    let _in_progress = InProgress(&state.in_progress);
    state.cancelled.store(false, Ordering::SeqCst);

    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let redirect_uri = oauth::redirect_uri(&endpoints, listener.local_addr()?.port());
    let pkce = oauth::pkce();
    let expected_state = new_id();
    let url = oauth::authorization_url(&endpoints, &client, &redirect_uri, &expected_state, &pkce.challenge)?;

    app.opener()
        .open_url(url.as_str(), None::<&str>)
        .map_err(|error| AppError::Auth(error.to_string()))?;

    let cancelled = state.cancelled.clone();
    let code = tauri::async_runtime::spawn_blocking(move || {
        oauth::wait_for_code(listener, &expected_state, &cancelled, CONNECT_TIMEOUT)
    })
    .await
    .map_err(|error| AppError::Auth(error.to_string()))??;

    let mut tokens = oauth::exchange_code(&endpoints, &client, &code, &pkce.verifier, &redirect_uri).await?;
    let email = fetch_email(provider, &tokens.access_token).await?;

    let account_id = upsert(&db.conn(), provider, &email)?;
    if tokens.refresh_token.is_none() {
        tokens.refresh_token = load_tokens(&secrets, &account_id)?.and_then(|previous| previous.refresh_token);
    }
    save_tokens(&secrets, &account_id, &tokens)?;

    Ok(AccountInfo {
        id: account_id,
        provider: provider.as_str().to_string(),
        email,
        needs_reconnect: false,
    })
}

#[tauri::command(async)]
pub fn account_cancel_connect(state: State<'_, ConnectState>) {
    state.cancelled.store(true, Ordering::SeqCst);
}

#[tauri::command(async)]
pub fn account_remove(db: State<'_, Db>, secrets: State<'_, Secrets>, id: String) -> AppResult<()> {
    remove(&db.conn(), &secrets, &id)
}

#[cfg(test)]
mod tests {
    use super::oauth::tests::serve_json;
    use super::*;

    fn db() -> Db {
        Db::in_memory(&[MIGRATIONS]).unwrap()
    }

    fn endpoints(token_url: String) -> Endpoints {
        Endpoints { token_url, ..Provider::Google.endpoints() }
    }

    fn tokens(access: &str, refresh: Option<&str>, expires_in_ms: i64) -> Tokens {
        Tokens {
            access_token: access.into(),
            refresh_token: refresh.map(str::to_string),
            expires_at: now_ms() + expires_in_ms,
        }
    }

    #[test]
    fn provider_configuration_is_validated() {
        let secrets = Secrets::in_memory();
        assert!(save_client(&secrets, Provider::Google, "id", None).is_err());
        assert!(save_client(&secrets, Provider::Google, "  ", Some("secret")).is_err());
        assert!(load_client(&secrets, Provider::Google).unwrap().is_none());

        save_client(&secrets, Provider::Google, " id ", Some(" secret ")).unwrap();
        save_client(&secrets, Provider::Microsoft, "ms-id", Some("  ")).unwrap();
        let google = load_client(&secrets, Provider::Google).unwrap().unwrap();
        assert_eq!((google.id.as_str(), google.secret.as_deref()), ("id", Some("secret")));
        assert!(load_client(&secrets, Provider::Microsoft).unwrap().unwrap().secret.is_none());
        assert!(Provider::parse("yahoo").is_err());
    }

    #[test]
    fn same_address_reconnects_the_existing_account() {
        let db = db();
        let conn = db.conn();
        let first = upsert(&conn, Provider::Google, "Alex@Example.com").unwrap();
        set_needs_reconnect(&conn, &first, true).unwrap();

        assert_eq!(upsert(&conn, Provider::Google, "alex@example.com").unwrap(), first);
        // Another address of the same provider is a separate account
        assert_ne!(upsert(&conn, Provider::Google, "school@example.com").unwrap(), first);
        assert_ne!(upsert(&conn, Provider::Microsoft, "alex@example.com").unwrap(), first);

        let accounts = list(&conn).unwrap();
        assert_eq!(accounts.len(), 3);
        assert!(!accounts[0].needs_reconnect);
    }

    #[test]
    fn valid_token_is_returned_without_any_request() {
        let (db, secrets) = (db(), Secrets::in_memory());
        let id = upsert(&db.conn(), Provider::Google, "a@example.com").unwrap();
        save_tokens(&secrets, &id, &tokens("current", Some("refresh"), 600_000)).unwrap();

        // The token URL is unreachable: any network call would fail the test
        let token = tauri::async_runtime::block_on(refreshed_token(
            &db, &secrets, &id, Provider::Google, &endpoints("http://127.0.0.1:1".into()),
        ));
        assert_eq!(token.unwrap(), "current");
    }

    #[test]
    fn expired_token_is_refreshed_and_keeps_its_refresh_token() {
        let (db, secrets) = (db(), Secrets::in_memory());
        save_client(&secrets, Provider::Google, "id", Some("secret")).unwrap();
        let id = upsert(&db.conn(), Provider::Google, "a@example.com").unwrap();
        save_tokens(&secrets, &id, &tokens("old", Some("refresh"), -1)).unwrap();

        let server = serve_json("200 OK", r#"{"access_token":"new","expires_in":3600}"#, 1);
        let token = tauri::async_runtime::block_on(refreshed_token(&db, &secrets, &id, Provider::Google, &endpoints(server)));
        assert_eq!(token.unwrap(), "new");

        let stored = load_tokens(&secrets, &id).unwrap().unwrap();
        assert_eq!(stored.refresh_token.as_deref(), Some("refresh"));
    }

    #[test]
    fn revoked_access_flags_the_account_but_network_errors_do_not() {
        let (db, secrets) = (db(), Secrets::in_memory());
        save_client(&secrets, Provider::Google, "id", Some("secret")).unwrap();
        let id = upsert(&db.conn(), Provider::Google, "a@example.com").unwrap();
        save_tokens(&secrets, &id, &tokens("old", Some("refresh"), -1)).unwrap();

        let offline = tauri::async_runtime::block_on(refreshed_token(
            &db, &secrets, &id, Provider::Google, &endpoints("http://127.0.0.1:1".into()),
        ));
        assert!(matches!(offline, Err(AppError::Fetch(_))));
        assert!(!list(&db.conn()).unwrap()[0].needs_reconnect);

        let server = serve_json("400 Bad Request", r#"{"error":"invalid_grant"}"#, 1);
        let revoked = tauri::async_runtime::block_on(refreshed_token(&db, &secrets, &id, Provider::Google, &endpoints(server)));
        assert!(matches!(revoked, Err(AppError::Auth(_))));
        assert!(list(&db.conn()).unwrap()[0].needs_reconnect);
    }

    #[test]
    fn removing_an_account_drops_its_tokens() {
        let (db, secrets) = (db(), Secrets::in_memory());
        let id = upsert(&db.conn(), Provider::Microsoft, "a@example.com").unwrap();
        save_tokens(&secrets, &id, &tokens("t", Some("r"), 1000)).unwrap();

        remove(&db.conn(), &secrets, &id).unwrap();
        assert!(list(&db.conn()).unwrap().is_empty());
        assert!(load_tokens(&secrets, &id).unwrap().is_none());
        assert!(matches!(remove(&db.conn(), &secrets, &id), Err(AppError::NotFound)));
    }

    #[test]
    fn email_is_read_from_each_provider_identity() {
        let google = serde_json::json!({ "email": "g@example.com" });
        let work = serde_json::json!({ "mail": "w@ynov.com", "userPrincipalName": "w@tenant.onmicrosoft.com" });
        let personal = serde_json::json!({ "mail": null, "userPrincipalName": "p@outlook.com" });

        assert_eq!(email_from_identity(Provider::Google, &google).as_deref(), Some("g@example.com"));
        assert_eq!(email_from_identity(Provider::Microsoft, &work).as_deref(), Some("w@ynov.com"));
        assert_eq!(email_from_identity(Provider::Microsoft, &personal).as_deref(), Some("p@outlook.com"));
        assert!(email_from_identity(Provider::Google, &serde_json::json!({})).is_none());
    }
}
