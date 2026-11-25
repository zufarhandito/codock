//! Google OAuth 2.0 Loopback + PKCE (S256), Granular Consent parser,
//! OS Keyring refresh_token storage, and in-memory access_token auto-refresh.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

pub const KEYRING_SERVICE: &str = "codock-google";

pub const SCOPE_OPENID: &str = "openid";
pub const SCOPE_EMAIL: &str = "email";
pub const SCOPE_PROFILE: &str = "profile";
pub const SCOPE_CALENDAR_LIST_RO: &str =
    "https://www.googleapis.com/auth/calendar.calendarlist.readonly";
pub const SCOPE_CALENDAR_EVENTS: &str = "https://www.googleapis.com/auth/calendar.events";
pub const SCOPE_TASKS: &str = "https://www.googleapis.com/auth/tasks";
pub const SCOPE_DRIVE_APPDATA: &str = "https://www.googleapis.com/auth/drive.appdata";

pub const REQUESTED_SCOPES: &[&str] = &[
    SCOPE_OPENID,
    SCOPE_EMAIL,
    SCOPE_PROFILE,
    SCOPE_CALENDAR_LIST_RO,
    SCOPE_CALENDAR_EVENTS,
    SCOPE_TASKS,
    SCOPE_DRIVE_APPDATA,
];

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GoogleOAuthConfig {
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
}

impl GoogleOAuthConfig {
    /// Load OAuth Desktop credentials from `config/google_oauth.json` or env vars.
    /// Never hardcodes client secrets in source code.
    pub fn load(resource_root: &Path) -> Result<Self, String> {
        if let Ok(env_id) = std::env::var("CODOCK_GOOGLE_CLIENT_ID") {
            let trimmed = env_id.trim();
            if !trimmed.is_empty() && !trimmed.contains("YOUR_DESKTOP_CLIENT_ID") {
                let secret = std::env::var("CODOCK_GOOGLE_CLIENT_SECRET")
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && !s.contains("OPTIONAL_DESKTOP_CLIENT_SECRET"));
                return Ok(Self {
                    client_id: trimmed.to_string(),
                    client_secret: secret,
                });
            }
        }

        let cfg_path = resource_root.join("config").join("google_oauth.json");
        if let Ok(raw) = std::fs::read_to_string(&cfg_path) {
            let mut parsed: GoogleOAuthConfig = serde_json::from_str(&raw)
                .map_err(|e| format!("Invalid google_oauth.json: {e}"))?;
            parsed.client_id = parsed.client_id.trim().to_string();
            if parsed.client_id.is_empty() || parsed.client_id.contains("YOUR_DESKTOP_CLIENT_ID") {
                return Err("Set real client_id in config/google_oauth.json".to_string());
            }
            parsed.client_secret = parsed
                .client_secret
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && !s.contains("OPTIONAL_DESKTOP_CLIENT_SECRET"));
            return Ok(parsed);
        }

        if let Some(baked_id) = option_env!("CODOCK_GOOGLE_CLIENT_ID") {
            let trimmed = baked_id.trim();
            if !trimmed.is_empty() && !trimmed.contains("YOUR_DESKTOP_CLIENT_ID") {
                let secret = option_env!("CODOCK_GOOGLE_CLIENT_SECRET")
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && !s.contains("OPTIONAL_DESKTOP_CLIENT_SECRET"));
                return Ok(Self {
                    client_id: trimmed.to_string(),
                    client_secret: secret,
                });
            }
        }

        Err(format!(
            "Missing {}. Copy config/google_oauth.example.json or run with --mock-google.",
            cfg_path.display()
        ))
    }
}

/// Granular Google OAuth consent flags parsed safely from Google's returned `scope` string.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrantedScopes {
    pub raw: String,
    pub profile: bool,
    pub calendar_list: bool,
    pub calendar_events: bool,
    pub tasks: bool,
    pub drive_appdata: bool,
}

impl GrantedScopes {
    pub fn parse(scope_str: &str) -> Self {
        let tokens: HashSet<&str> = scope_str.split_whitespace().collect();
        let profile = tokens.contains(SCOPE_OPENID)
            || tokens.contains(SCOPE_EMAIL)
            || tokens.contains(SCOPE_PROFILE)
            || tokens.contains("https://www.googleapis.com/auth/userinfo.email")
            || tokens.contains("https://www.googleapis.com/auth/userinfo.profile");
        let calendar_list = tokens.contains(SCOPE_CALENDAR_LIST_RO)
            || tokens.contains("https://www.googleapis.com/auth/calendar")
            || tokens.contains("https://www.googleapis.com/auth/calendar.readonly");
        let calendar_events = tokens.contains(SCOPE_CALENDAR_EVENTS)
            || tokens.contains("https://www.googleapis.com/auth/calendar");
        let tasks = tokens.contains(SCOPE_TASKS);
        let drive_appdata = tokens.contains(SCOPE_DRIVE_APPDATA);

        Self {
            raw: scope_str.split_whitespace().collect::<Vec<_>>().join(" "),
            profile,
            calendar_list,
            calendar_events,
            tasks,
            drive_appdata,
        }
    }

    pub fn full_mock() -> Self {
        Self::parse(&REQUESTED_SCOPES.join(" "))
    }

    pub fn can_sync_calendar(&self) -> bool {
        self.calendar_events || self.calendar_list
    }

    pub fn missing_permissions_summary(&self) -> Option<String> {
        let mut missing = Vec::new();
        if !self.calendar_events {
            missing.push("Calendar");
        }
        if !self.tasks {
            missing.push("Tasks");
        }
        if !self.drive_appdata {
            missing.push("Cloud Save");
        }
        if missing.is_empty() {
            None
        } else {
            Some(format!("Not granted: {}", missing.join(", ")))
        }
    }
}

#[derive(Debug, Clone)]
pub struct PkceChallenge {
    pub code_verifier: String,
    pub code_challenge: String,
    pub state: String,
}

/// Generate cryptographically random PKCE verifier + S256 challenge + anti-CSRF state.
pub fn generate_pkce() -> Result<PkceChallenge, String> {
    let mut verifier_bytes = [0u8; 32];
    let mut state_bytes = [0u8; 24];
    getrandom::getrandom(&mut verifier_bytes)
        .map_err(|e| format!("OS RNG failed (verifier): {e}"))?;
    getrandom::getrandom(&mut state_bytes).map_err(|e| format!("OS RNG failed (state): {e}"))?;

    let code_verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
    let code_challenge = pkce_s256_challenge(&code_verifier);
    let state = URL_SAFE_NO_PAD.encode(state_bytes);
    Ok(PkceChallenge {
        code_verifier,
        code_challenge,
        state,
    })
}

/// Compute RFC 7636 PKCE S256 code_challenge = BASE64URL-ENCODE(SHA256(ASCII(code_verifier))).
pub fn pkce_s256_challenge(code_verifier: &str) -> String {
    let digest = Sha256::digest(code_verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

pub fn build_auth_url(cfg: &GoogleOAuthConfig, redirect_uri: &str, pkce: &PkceChallenge) -> String {
    let scopes = REQUESTED_SCOPES.join(" ");
    format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&code_challenge={}&code_challenge_method=S256&state={}&access_type=offline&prompt=consent",
        url_encode(&cfg.client_id),
        url_encode(redirect_uri),
        url_encode(&scopes),
        url_encode(&pkce.code_challenge),
        url_encode(&pkce.state),
    )
}

/// Parse callback query string `/callback?code=...&state=...` and validate anti-CSRF `state`.
pub fn parse_and_validate_callback(
    request_url: &str,
    expected_state: &str,
) -> Result<String, String> {
    let query = request_url
        .split_once('?')
        .map(|(_, q)| q)
        .unwrap_or_default();
    let mut code: Option<String> = None;
    let mut state: Option<String> = None;
    let mut error: Option<String> = None;

    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            let val = url_decode(v);
            match k {
                "code" => code = Some(val),
                "state" => state = Some(val),
                "error" => error = Some(val),
                _ => {}
            }
        }
    }

    if let Some(err) = error {
        return Err(format!("Google sign-in cancelled/denied: {err}"));
    }
    let received_state = state.ok_or_else(|| "Missing OAuth state in callback".to_string())?;
    if received_state != expected_state {
        return Err("OAuth state mismatch (CSRF protection triggered)".to_string());
    }
    code.ok_or_else(|| "Missing authorization code in callback".to_string())
}

#[derive(Debug, Clone)]
pub struct TokenBundle {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_at: Instant,
    pub granted_scopes: GrantedScopes,
}

impl TokenBundle {
    /// True if access token expires within 5 minutes (proactive refresh window).
    pub fn needs_refresh(&self) -> bool {
        Instant::now() + Duration::from_secs(300) >= self.expires_at
    }
}

#[derive(Debug, Deserialize)]
struct GoogleTokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default = "default_expires_in")]
    expires_in: u64,
    #[serde(default)]
    scope: String,
}

fn default_expires_in() -> u64 {
    3600
}

/// Full interactive desktop OAuth 2.0 loopback flow using ephemeral `tiny_http` on `127.0.0.1:0`.
pub fn run_interactive_login(cfg: &GoogleOAuthConfig) -> Result<TokenBundle, String> {
    let pkce = generate_pkce()?;
    let server = tiny_http::Server::http("127.0.0.1:0")
        .map_err(|e| format!("Failed to bind OAuth loopback server: {e}"))?;
    let port = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .ok_or_else(|| "Could not determine ephemeral loopback port".to_string())?;
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");
    let auth_url = build_auth_url(cfg, &redirect_uri, &pkce);

    open::that(&auth_url).map_err(|e| format!("Failed to open browser for Google sign-in: {e}"))?;

    // Wait up to 3 minutes for the loopback redirect, ignoring favicon requests
    let deadline = Instant::now() + Duration::from_secs(180);
    let auth_code = loop {
        let now = Instant::now();
        if now >= deadline {
            return Err("Google login timed out waiting for browser callback".to_string());
        }
        let wait = (deadline - now).min(Duration::from_secs(2));
        match server.recv_timeout(wait) {
            Ok(Some(req)) => {
                let url = req.url().to_string();
                if !url.starts_with("/callback") {
                    let _ = req.respond(tiny_http::Response::from_string("Codock OAuth listener").with_status_code(404));
                    continue;
                }
                match parse_and_validate_callback(&url, &pkce.state) {
                    Ok(code) => {
                        let html = "<!doctype html><html><head><meta charset='utf-8'><title>Codock</title></head><body style='font-family:monospace;background:#F4EBD9;color:#241F2B;display:flex;align-items:center;justify-content:center;height:100vh;margin:0'><div style='border:3px solid #241F2B;background:#DEC9A8;padding:24px 32px;text-align:center'><h2>Codock is connected!</h2><p>You can close this tab and return to the riverbank.</p></div></body></html>";
                        let header = tiny_http::Header::from_bytes(
                            &b"Content-Type"[..],
                            &b"text/html; charset=utf-8"[..],
                        )
                        .unwrap();
                        let _ = req.respond(tiny_http::Response::from_string(html).with_header(header));
                        break code;
                    }
                    Err(err) => {
                        let html = format!("<!doctype html><html><body style='font-family:monospace;background:#F4EBD9;color:#241F2B;padding:32px'><h2>Sign-in failed</h2><p>{err}</p></body></html>");
                        let _ = req.respond(tiny_http::Response::from_string(html).with_status_code(400));
                        return Err(err);
                    }
                }
            }
            Ok(None) => continue,
            Err(e) => return Err(format!("OAuth loopback error: {e}")),
        }
    };
    drop(server); // Immediately shut down ephemeral HTTP server!

    exchange_code_for_tokens(cfg, &auth_code, &pkce.code_verifier, &redirect_uri)
}

fn exchange_code_for_tokens(
    cfg: &GoogleOAuthConfig,
    code: &str,
    code_verifier: &str,
    redirect_uri: &str,
) -> Result<TokenBundle, String> {
    let mut form: Vec<(&str, &str)> = vec![
        ("code", code),
        ("client_id", &cfg.client_id),
        ("code_verifier", code_verifier),
        ("redirect_uri", redirect_uri),
        ("grant_type", "authorization_code"),
    ];
    if let Some(secret) = cfg.client_secret.as_deref() {
        form.push(("client_secret", secret));
    }

    let resp = ureq::post("https://oauth2.googleapis.com/token")
        .timeout(Duration::from_secs(15))
        .send_form(&form)
        .map_err(|e| format!("Token exchange failed: {e}"))?;

    let body: GoogleTokenResponse = resp
        .into_json()
        .map_err(|e| format!("Invalid token JSON: {e}"))?;
    let granted_scopes = GrantedScopes::parse(&body.scope);
    Ok(TokenBundle {
        access_token: body.access_token,
        refresh_token: body.refresh_token,
        expires_at: Instant::now() + Duration::from_secs(body.expires_in),
        granted_scopes,
    })
}

pub fn refresh_access_token(
    cfg: &GoogleOAuthConfig,
    refresh_token: &str,
    fallback_scopes: &str,
) -> Result<TokenBundle, String> {
    let mut form: Vec<(&str, &str)> = vec![
        ("client_id", &cfg.client_id),
        ("refresh_token", refresh_token),
        ("grant_type", "refresh_token"),
    ];
    if let Some(secret) = cfg.client_secret.as_deref() {
        form.push(("client_secret", secret));
    }

    let resp = ureq::post("https://oauth2.googleapis.com/token")
        .timeout(Duration::from_secs(15))
        .send_form(&form)
        .map_err(|e| format!("Token refresh failed: {e}"))?;

    let body: GoogleTokenResponse = resp
        .into_json()
        .map_err(|e| format!("Invalid refresh JSON: {e}"))?;
    let scope_str = if body.scope.trim().is_empty() {
        fallback_scopes
    } else {
        &body.scope
    };
    Ok(TokenBundle {
        access_token: body.access_token,
        refresh_token: body.refresh_token.or_else(|| Some(refresh_token.to_string())),
        expires_at: Instant::now() + Duration::from_secs(body.expires_in),
        granted_scopes: GrantedScopes::parse(scope_str),
    })
}

/// Best-effort token revocation on Disconnect.
pub fn revoke_token_best_effort(token: &str) {
    let _ = ureq::post("https://oauth2.googleapis.com/revoke")
        .timeout(Duration::from_secs(8))
        .send_form(&[("token", token)]);
}

// -----------------------------------------------------------------------------
// OS Keyring Secure Refresh Token Storage (keyed by Google `sub`)
// -----------------------------------------------------------------------------

pub fn store_refresh_token(sub: &str, refresh_token: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, sub)
        .map_err(|e| format!("Keyring entry failed: {e}"))?;
    entry
        .set_password(refresh_token)
        .map_err(|e| format!("Keyring store failed: {e}"))
}

pub fn load_refresh_token(sub: &str) -> Result<Option<String>, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, sub)
        .map_err(|e| format!("Keyring entry failed: {e}"))?;
    match entry.get_password() {
        Ok(pw) => Ok(Some(pw)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("Keyring read failed: {e}")),
    }
}

pub fn delete_refresh_token(sub: &str) {
    if let Ok(entry) = keyring::Entry::new(KEYRING_SERVICE, sub) {
        let _ = entry.delete_credential();
    }
}

// -----------------------------------------------------------------------------
// Minimal URL percent-encoding/decoding (no extra crate needed!)
// -----------------------------------------------------------------------------

pub fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
