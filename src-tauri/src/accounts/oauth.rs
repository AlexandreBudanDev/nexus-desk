//! OAuth 2.0 authorization code flow for desktop apps: system browser, loopback redirect
//! and PKCE (RFC 8252). Nothing here knows about a specific provider.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::db::{new_id, now_ms};
use crate::error::{AppError, AppResult};

const HTTP_TIMEOUT: Duration = Duration::from_secs(20);
const POLL_INTERVAL: Duration = Duration::from_millis(150);

#[derive(Debug, Clone)]
pub struct Endpoints {
    pub auth_url: String,
    pub token_url: String,
    /// Host used in the redirect URI: providers differ on which loopback spelling they accept
    pub redirect_host: &'static str,
    pub scopes: &'static str,
    pub extra_auth_params: &'static [(&'static str, &'static str)],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Client {
    pub id: String,
    // Google issues a "secret" even to desktop apps; it is not confidential but is required
    pub secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    /// Milliseconds since the Unix epoch
    pub expires_at: i64,
}

pub enum RefreshError {
    /// The refresh token is no longer accepted: the user has to connect again
    Revoked,
    Other(String),
}

pub struct Pkce {
    pub verifier: String,
    pub challenge: String,
}

pub fn pkce() -> Pkce {
    // Two v4 UUIDs: 244 random bits from the OS generator, within the 43-128 characters allowed
    let verifier = format!("{}{}", new_id().replace('-', ""), new_id().replace('-', ""));
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    Pkce { verifier, challenge }
}

pub fn redirect_uri(endpoints: &Endpoints, port: u16) -> String {
    format!("http://{}:{port}", endpoints.redirect_host)
}

pub fn authorization_url(
    endpoints: &Endpoints,
    client: &Client,
    redirect_uri: &str,
    state: &str,
    challenge: &str,
) -> AppResult<Url> {
    let mut url = Url::parse(&endpoints.auth_url).map_err(|_| AppError::Auth("invalid authorization URL".into()))?;
    url.query_pairs_mut()
        .append_pair("client_id", &client.id)
        .append_pair("response_type", "code")
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("scope", endpoints.scopes)
        .append_pair("state", state)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256")
        .extend_pairs(endpoints.extra_auth_params);
    Ok(url)
}

/// Blocks until the browser is redirected to `listener` with an authorization code.
pub fn wait_for_code(
    listener: TcpListener,
    expected_state: &str,
    cancelled: &AtomicBool,
    timeout: Duration,
) -> AppResult<String> {
    listener.set_nonblocking(true)?;
    let deadline = Instant::now() + timeout;

    loop {
        if cancelled.load(Ordering::SeqCst) {
            return Err(AppError::Cancelled);
        }
        if Instant::now() >= deadline {
            return Err(AppError::Auth("timeout".into()));
        }

        let mut stream = match listener.accept() {
            Ok((stream, _)) => stream,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(POLL_INTERVAL);
                continue;
            }
            Err(error) => return Err(error.into()),
        };

        let Some(query) = read_callback_query(&mut stream) else {
            respond(&mut stream, "404 Not Found", "Page introuvable.");
            continue;
        };
        let param = |name: &str| query.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str());

        if let Some(error) = param("error") {
            respond(&mut stream, "200 OK", "La connexion a été annulée. Vous pouvez fermer cet onglet.");
            return Err(if error == "access_denied" {
                AppError::Cancelled
            } else {
                AppError::Auth(error.to_string())
            });
        }

        match (param("code"), param("state")) {
            (Some(code), Some(state)) if state == expected_state => {
                respond(&mut stream, "200 OK", "Connexion réussie. Vous pouvez fermer cet onglet et revenir à Nexus Desk.");
                return Ok(code.to_string());
            }
            // Anything else (favicon, stale tab, forged request) is ignored and we keep waiting
            _ => respond(&mut stream, "400 Bad Request", "Requête inattendue."),
        }
    }
}

/// Query parameters of a `GET /?...` request on the loopback listener.
fn read_callback_query(stream: &mut TcpStream) -> Option<Vec<(String, String)>> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(3))).ok()?;

    let mut request = Vec::new();
    let mut buffer = [0u8; 1024];
    while !request.windows(4).any(|window| window == b"\r\n\r\n") && request.len() < 16 * 1024 {
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => request.extend_from_slice(&buffer[..read]),
        }
    }

    let request = String::from_utf8_lossy(&request);
    let mut parts = request.lines().next()?.split_whitespace();
    let (method, target) = (parts.next()?, parts.next()?);
    if method != "GET" {
        return None;
    }
    let url = Url::parse(&format!("http://localhost{target}")).ok()?;
    if url.path() != "/" {
        return None;
    }
    Some(url.query_pairs().into_owned().collect())
}

fn respond(stream: &mut TcpStream, status: &str, message: &str) {
    let body = format!(
        "<!doctype html><html lang=\"fr\"><head><meta charset=\"utf-8\"><title>Nexus Desk</title></head>\
         <body style=\"font-family:-apple-system,Segoe UI,sans-serif;background:#0B1020;color:#E2E8F0;\
         display:flex;align-items:center;justify-content:center;height:100vh;margin:0\">\
         <p style=\"font-size:18px\">{message}</p></body></html>"
    );
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    error: Option<String>,
}

async fn request_tokens(endpoints: &Endpoints, form: &[(&str, &str)]) -> Result<Tokens, RefreshError> {
    let describe = |error: reqwest::Error| RefreshError::Other(error.without_url().to_string());

    let client = reqwest::Client::builder().timeout(HTTP_TIMEOUT).build().map_err(describe)?;
    let response = client.post(&endpoints.token_url).form(form).send().await.map_err(describe)?;
    let status = response.status();
    let body: TokenResponse = response.json().await.map_err(describe)?;

    match (body.access_token, body.error) {
        (Some(access_token), _) if status.is_success() => Ok(Tokens {
            access_token,
            refresh_token: body.refresh_token,
            expires_at: now_ms() + body.expires_in.unwrap_or(3600) * 1000,
        }),
        (_, Some(error)) if error == "invalid_grant" => Err(RefreshError::Revoked),
        (_, Some(error)) => Err(RefreshError::Other(error)),
        _ => Err(RefreshError::Other(format!("token endpoint answered {}", status.as_u16()))),
    }
}

pub async fn exchange_code(
    endpoints: &Endpoints,
    client: &Client,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
) -> AppResult<Tokens> {
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("code", code),
        ("code_verifier", verifier),
        ("redirect_uri", redirect_uri),
        ("client_id", client.id.as_str()),
    ];
    if let Some(secret) = client.secret.as_deref() {
        form.push(("client_secret", secret));
    }
    request_tokens(endpoints, &form).await.map_err(|error| match error {
        RefreshError::Revoked => AppError::Auth("authorization code rejected".into()),
        RefreshError::Other(message) => AppError::Auth(message),
    })
}

pub async fn refresh(endpoints: &Endpoints, client: &Client, refresh_token: &str) -> Result<Tokens, RefreshError> {
    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", client.id.as_str()),
    ];
    if let Some(secret) = client.secret.as_deref() {
        form.push(("client_secret", secret));
    }
    request_tokens(endpoints, &form).await
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use super::*;

    /// Answers the next `requests` HTTP requests with `body` (JSON) and returns the base URL.
    pub(crate) fn serve_json(status: &'static str, body: &'static str, requests: usize) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(requests) {
                let mut stream = stream.unwrap();
                let mut buffer = [0u8; 4096];
                let _ = stream.read(&mut buffer);
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        format!("http://{address}")
    }

    fn endpoints(token_url: String) -> Endpoints {
        Endpoints {
            auth_url: "https://auth.example.com/authorize".into(),
            token_url,
            redirect_host: "127.0.0.1",
            scopes: "openid calendar",
            extra_auth_params: &[("access_type", "offline")],
        }
    }

    fn client() -> Client {
        Client { id: "client-id".into(), secret: Some("client-secret".into()) }
    }

    fn browser_hits(port: u16, target: &'static str) {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream.write_all(format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes()).unwrap();
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
    }

    #[test]
    fn pkce_challenge_is_the_hash_of_the_verifier() {
        let pkce = pkce();
        assert_eq!(pkce.verifier.len(), 64);
        assert_eq!(pkce.challenge, URL_SAFE_NO_PAD.encode(Sha256::digest(pkce.verifier.as_bytes())));
        assert_ne!(pkce.verifier, super::pkce().verifier);
    }

    #[test]
    fn authorization_url_carries_every_parameter() {
        let url = authorization_url(&endpoints(String::new()), &client(), "http://127.0.0.1:4242", "st", "ch").unwrap();
        let query: Vec<(String, String)> = url.query_pairs().into_owned().collect();
        let get = |name: &str| query.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str());

        assert_eq!(get("client_id"), Some("client-id"));
        assert_eq!(get("redirect_uri"), Some("http://127.0.0.1:4242"));
        assert_eq!(get("scope"), Some("openid calendar"));
        assert_eq!(get("code_challenge_method"), Some("S256"));
        assert_eq!(get("access_type"), Some("offline"));
        // The secret never travels through the browser
        assert!(!url.as_str().contains("client-secret"));
    }

    #[test]
    fn callback_requires_the_expected_state() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let browser = std::thread::spawn(move || {
            browser_hits(port, "/favicon.ico");
            browser_hits(port, "/?code=stolen&state=wrong");
            browser_hits(port, "/?code=good%2Fcode&state=expected");
        });

        let code = wait_for_code(listener, "expected", &AtomicBool::new(false), Duration::from_secs(5)).unwrap();
        assert_eq!(code, "good/code");
        browser.join().unwrap();
    }

    #[test]
    fn callback_reports_denial_cancellation_and_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let browser = std::thread::spawn(move || browser_hits(port, "/?error=access_denied&state=s"));
        let denied = wait_for_code(listener, "s", &AtomicBool::new(false), Duration::from_secs(5));
        assert!(matches!(denied, Err(AppError::Cancelled)));
        browser.join().unwrap();

        let cancelled = Arc::new(AtomicBool::new(true));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        assert!(matches!(wait_for_code(listener, "s", &cancelled, Duration::from_secs(5)), Err(AppError::Cancelled)));

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let timed_out = wait_for_code(listener, "s", &AtomicBool::new(false), Duration::from_millis(200));
        assert!(matches!(timed_out, Err(AppError::Auth(message)) if message == "timeout"));
    }

    #[test]
    fn token_exchange_and_refresh() {
        let ok = serve_json("200 OK", r#"{"access_token":"at","refresh_token":"rt","expires_in":3600}"#, 1);
        let tokens = tauri::async_runtime::block_on(exchange_code(&endpoints(ok), &client(), "code", "verifier", "http://127.0.0.1:1")).unwrap();
        assert_eq!((tokens.access_token.as_str(), tokens.refresh_token.as_deref()), ("at", Some("rt")));
        assert!(tokens.expires_at > now_ms() + 3_500_000);

        let revoked = serve_json("400 Bad Request", r#"{"error":"invalid_grant"}"#, 1);
        let result = tauri::async_runtime::block_on(refresh(&endpoints(revoked), &client(), "old"));
        assert!(matches!(result, Err(RefreshError::Revoked)));

        let broken = serve_json("500 Internal Server Error", r#"{"error":"server_error"}"#, 1);
        let result = tauri::async_runtime::block_on(refresh(&endpoints(broken), &client(), "old"));
        assert!(matches!(result, Err(RefreshError::Other(message)) if message == "server_error"));
    }
}
