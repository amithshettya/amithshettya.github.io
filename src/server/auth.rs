use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use worker::{Env, Headers};

const SESSION_COOKIE: &str = "session";
const SESSION_TTL_SECS: u64 = 30 * 24 * 60 * 60;

type HmacSha256 = Hmac<Sha256>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionUser {
    pub sub: String,
    pub email: String,
    pub name: String,
    #[serde(default)]
    pub picture: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionClaims {
    #[serde(flatten)]
    pub user: SessionUser,
    pub exp: u64,
}

pub fn dev_mode(env: &Env) -> bool {
    env.var("DEV_AUTH_MODE")
        .map(|value| value.to_string() == "1")
        .unwrap_or(false)
}

fn auth_secret(env: &Env) -> Result<String, String> {
    let secret = env
        .var("AUTH_SECRET")
        .map_err(|_| "AUTH_SECRET is not set".to_string())?
        .to_string();

    if secret.is_empty() {
        return Err("AUTH_SECRET is empty".to_string());
    }

    Ok(secret)
}

fn now_secs() -> u64 {
    worker::Date::now().as_millis() / 1000
}

pub fn make_session(env: &Env, user: SessionUser) -> Result<String, String> {
    let claims = SessionClaims {
        user,
        exp: now_secs() + SESSION_TTL_SECS,
    };
    let payload = URL_SAFE_NO_PAD
        .encode(serde_json::to_vec(&claims).map_err(|error| error.to_string())?);

    let mut mac = HmacSha256::new_from_slice(auth_secret(env)?.as_bytes())
        .map_err(|error| error.to_string())?;
    mac.update(payload.as_bytes());
    let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());

    Ok(format!("{payload}.{signature}"))
}

pub fn parse_session(env: &Env, headers: &Headers) -> Option<SessionClaims> {
    let raw = cookie_value(headers, SESSION_COOKIE)?;
    let (payload, signature) = raw.split_once('.')?;

    let mut mac = HmacSha256::new_from_slice(auth_secret(env).ok()?.as_bytes()).ok()?;
    mac.update(payload.as_bytes());
    let signature = URL_SAFE_NO_PAD.decode(signature).ok()?;
    mac.verify_slice(&signature).ok()?;

    let claims: SessionClaims =
        serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload).ok()?).ok()?;

    (claims.exp > now_secs()).then_some(claims)
}

pub fn cookie(env: &Env, name: &str, value: &str, max_age: u64) -> String {
    let secure = if dev_mode(env) { "" } else { "; Secure" };
    format!("{name}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}")
}

pub fn clear_cookie(env: &Env, name: &str) -> String {
    cookie(env, name, "", 0)
}

pub fn session_cookie(env: &Env, value: &str) -> String {
    cookie(env, SESSION_COOKIE, value, SESSION_TTL_SECS)
}

pub fn clear_session_cookie(env: &Env) -> String {
    clear_cookie(env, SESSION_COOKIE)
}

pub fn cookie_value(headers: &Headers, name: &str) -> Option<String> {
    headers
        .get("cookie")
        .ok()
        .flatten()?
        .split(';')
        .find_map(|part| {
            let (key, value) = part.trim().split_once('=')?;
            (key == name).then(|| value.to_string())
        })
}
