use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use serde::Deserialize;
use worker::{Env, Headers, Method, Request, RequestInit, Response, Result, Url};

use super::auth::{self, SessionUser};

const OAUTH_STATE_COOKIE: &str = "oauth_state";
const OAUTH_STATE_TTL_SECS: u64 = 10 * 60;
const DEFAULT_NEXT: &str = "/dev/do";

pub fn handles(path: &str) -> bool {
    matches!(
        path,
        "/auth/google" | "/auth/google/callback" | "/auth/mock-google" | "/auth/logout"
    )
}

pub async fn handle(req: Request, env: Env) -> Result<Response> {
    match req.path().as_str() {
        "/auth/google" => start(&req, &env),
        "/auth/google/callback" => callback(&req, &env).await,
        "/auth/mock-google" => mock_page(&env),
        "/auth/logout" => logout(&req, &env),
        _ => Response::error("not found", 404),
    }
}

fn start(req: &Request, env: &Env) -> Result<Response> {
    let origin = match origin(req, env) {
        Ok(origin) => origin,
        Err(error) => return Response::error(error, 500),
    };

    let next = sanitize_next(
        query_param(req, "next")
            .as_deref()
            .unwrap_or(DEFAULT_NEXT),
    );
    let state = format!(
        "{}.{}",
        uuid::Uuid::new_v4(),
        URL_SAFE_NO_PAD.encode(next.as_bytes())
    );
    let cookies = vec![auth::cookie(
        env,
        OAUTH_STATE_COOKIE,
        &state,
        OAUTH_STATE_TTL_SECS,
    )];

    if mock_google(env) {
        let mut url = parse_url(&format!("{origin}/auth/mock-google"))?;
        url.query_pairs_mut().append_pair("state", &state);
        return redirect(url.as_str(), &cookies);
    }

    let client_id = match env.var("GOOGLE_CLIENT_ID") {
        Ok(value) => value.to_string(),
        Err(_) => return Response::error("Google OAuth is not configured", 500),
    };
    let redirect_uri = format!("{origin}/auth/google/callback");

    let mut url = parse_url("https://accounts.google.com/o/oauth2/v2/auth")?;
    url.query_pairs_mut()
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", "openid email profile")
        .append_pair("state", &state)
        .append_pair("prompt", "select_account")
        .append_pair("access_type", "online");

    redirect(url.as_str(), &cookies)
}

async fn callback(req: &Request, env: &Env) -> Result<Response> {
    let query_state = query_param(req, "state").unwrap_or_default();
    let cookie_state = auth::cookie_value(req.headers(), OAUTH_STATE_COOKIE).unwrap_or_default();

    if query_state.is_empty() || query_state != cookie_state {
        return Response::error("invalid oauth state", 400);
    }

    if let Some(error) = query_param(req, "error") {
        return Response::error(format!("Google sign-in failed: {error}"), 400);
    }

    let next = state_next(&query_state).unwrap_or_else(|| DEFAULT_NEXT.to_string());
    let code = query_param(req, "code").unwrap_or_default();

    if code.is_empty() {
        return Response::error("missing oauth code", 400);
    }

    let user = if let Some(user) = parse_mock_code(&code) {
        if !mock_google(env) {
            return Response::error("mock Google is not enabled", 400);
        }
        user
    } else {
        match exchange_code(req, env, &code).await {
            Ok(user) => user,
            Err(error) => return Response::error(error, 502),
        }
    };

    let token = match auth::make_session(env, user) {
        Ok(token) => token,
        Err(error) => return Response::error(error, 500),
    };

    let cookies = [
        auth::session_cookie(env, &token),
        auth::clear_cookie(env, OAUTH_STATE_COOKIE),
    ];
    let origin = match origin(req, env) {
        Ok(origin) => origin,
        Err(error) => return Response::error(error, 500),
    };

    redirect(&format!("{origin}{next}"), &cookies)
}

fn mock_page(env: &Env) -> Result<Response> {
    if !mock_google(env) {
        return Response::error("not found", 404);
    }

    Response::from_html(include_str!("../../assets/mock-google.html"))
}

fn logout(req: &Request, env: &Env) -> Result<Response> {
    let origin = match origin(req, env) {
        Ok(origin) => origin,
        Err(error) => return Response::error(error, 500),
    };
    let next = sanitize_next(
        query_param(req, "next")
            .as_deref()
            .unwrap_or("/"),
    );

    redirect(
        &format!("{origin}{next}"),
        &[
            auth::clear_session_cookie(env),
            auth::clear_cookie(env, OAUTH_STATE_COOKIE),
        ],
    )
}

fn mock_google(env: &Env) -> bool {
    auth::dev_mode(env)
        || env
            .var("GOOGLE_MOCK")
            .map(|value| value.to_string() == "1")
            .unwrap_or(false)
}

fn origin(req: &Request, env: &Env) -> Result<String, String> {
    if let Ok(value) = env.var("PUBLIC_ORIGIN") {
        let value = value.to_string();
        if !value.is_empty() {
            return Ok(value.trim_end_matches('/').to_string());
        }
    }

    req.url()
        .map(|url| url.origin().ascii_serialization())
        .map_err(|error| error.to_string())
}

fn query_param(req: &Request, name: &str) -> Option<String> {
    req.url()
        .ok()?
        .query_pairs()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
}

fn sanitize_next(next: &str) -> String {
    if !next.starts_with('/') || next.starts_with("//") || next.contains('\\') {
        return DEFAULT_NEXT.to_string();
    }

    let trimmed = next.trim_end_matches('/');
    let candidate = if trimmed.is_empty() { "/" } else { trimmed };
    candidate.chars().take(512).collect()
}

fn state_next(state: &str) -> Option<String> {
    let (_, payload) = state.split_once('.')?;
    let bytes = URL_SAFE_NO_PAD.decode(payload).ok()?;
    let next = String::from_utf8(bytes).ok()?;
    Some(sanitize_next(&next))
}

fn parse_mock_code(code: &str) -> Option<SessionUser> {
    let encoded = code.strip_prefix("mock:")?;
    let bytes = URL_SAFE_NO_PAD.decode(encoded).ok()?;
    let raw = String::from_utf8(bytes).ok()?;
    let (email, name) = raw.split_once('|')?;

    if email.is_empty() {
        return None;
    }

    Some(SessionUser {
        sub: format!("mock:{email}"),
        email: email.to_string(),
        name: if name.is_empty() {
            email.to_string()
        } else {
            name.to_string()
        },
        picture: None,
    })
}

async fn exchange_code(req: &Request, env: &Env, code: &str) -> Result<SessionUser, String> {
    let client_id = env
        .var("GOOGLE_CLIENT_ID")
        .map_err(|_| "Google OAuth is not configured".to_string())?
        .to_string();
    let client_secret = env
        .var("GOOGLE_CLIENT_SECRET")
        .map_err(|_| "Google OAuth is not configured".to_string())?
        .to_string();
    let redirect_uri = format!("{}/auth/google/callback", origin(req, env)?);

    let body = form_body(&[
        ("client_id", &client_id),
        ("client_secret", &client_secret),
        ("code", code),
        ("grant_type", "authorization_code"),
        ("redirect_uri", &redirect_uri),
    ]);

    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(worker::wasm_bindgen::JsValue::from_str(&body)));

    let headers = Headers::new();
    headers
        .set("content-type", "application/x-www-form-urlencoded")
        .map_err(|error| error.to_string())?;
    init.with_headers(headers);

    let request = Request::new_with_init("https://oauth2.googleapis.com/token", &init)
        .map_err(|error| error.to_string())?;
    let mut response = worker::Fetch::Request(request)
        .send()
        .await
        .map_err(|error| error.to_string())?;

    if response.status_code() >= 400 {
        return Err(format!(
            "Google token exchange failed ({})",
            response.status_code()
        ));
    }

    let token: TokenResponse = response.json().await.map_err(|error| error.to_string())?;
    let access_token = token.access_token.ok_or_else(|| {
        token
            .error_description
            .or(token.error)
            .unwrap_or_else(|| "Google did not return an access token".to_string())
    })?;

    let request = Request::new(
        "https://openidconnect.googleapis.com/v1/userinfo",
        Method::Get,
    )
    .map_err(|error| error.to_string())?;
    request
        .headers()
        .set("authorization", &format!("Bearer {access_token}"))
        .map_err(|error| error.to_string())?;

    let mut response = worker::Fetch::Request(request)
        .send()
        .await
        .map_err(|error| error.to_string())?;

    if response.status_code() >= 400 {
        return Err(format!(
            "Google userinfo request failed ({})",
            response.status_code()
        ));
    }

    let profile: GoogleProfile = response.json().await.map_err(|error| error.to_string())?;

    if profile.email_verified == Some(false) {
        return Err("Google account email is not verified".to_string());
    }

    Ok(SessionUser {
        sub: profile.sub,
        email: profile.email.clone(),
        name: profile.name.unwrap_or(profile.email),
        picture: profile.picture,
    })
}

fn form_body(pairs: &[(&str, &str)]) -> String {
    let mut url = Url::parse("https://oauth.local/").expect("valid placeholder url");
    url.query_pairs_mut().extend_pairs(pairs.iter().copied());
    url.query().unwrap_or_default().to_string()
}

fn parse_url(value: &str) -> Result<Url> {
    Url::parse(value).map_err(|error| worker::Error::RustError(error.to_string()))
}

fn redirect(url: &str, cookies: &[String]) -> Result<Response> {
    let headers = Headers::new();
    headers.set("location", url)?;
    for cookie in cookies {
        headers.append("set-cookie", cookie)?;
    }

    Ok(Response::builder()
        .with_status(302)
        .with_headers(headers)
        .empty())
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

#[derive(Deserialize)]
struct GoogleProfile {
    sub: String,
    email: String,
    name: Option<String>,
    picture: Option<String>,
    email_verified: Option<bool>,
}
