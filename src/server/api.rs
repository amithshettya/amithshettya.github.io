use serde::{de::DeserializeOwned, Serialize};
use worker::{Env, Headers, Method, Request, RequestInit, Response, Result};

use super::auth::{self, SessionUser};
use super::store::{NewNote, Note};
use crate::tools::model::{
    LeetcodeState, ProgressUpdate, RewardChange, RewireState, SettingsUpdate,
};

#[derive(Serialize)]
pub struct MeResponse {
    pub user: Option<PublicUser>,
}

#[derive(Serialize)]
pub struct PublicUser {
    pub sub: String,
    pub email: String,
    pub name: String,
    pub picture: Option<String>,
}

impl From<SessionUser> for PublicUser {
    fn from(user: SessionUser) -> Self {
        Self {
            sub: user.sub,
            email: user.email,
            name: user.name,
            picture: user.picture,
        }
    }
}

#[derive(Serialize)]
pub struct NotesResponse {
    pub notes: Vec<Note>,
}

pub fn handles(path: &str) -> bool {
    path == "/api/me"
        || path == "/api/dev/login"
        || path == "/api/dev/logout"
        || path == "/api/test/notes"
        || path.starts_with("/api/test/notes/")
        || path == "/api/leetcode"
        || path == "/api/leetcode/settings"
        || path.starts_with("/api/leetcode/progress/")
        || path == "/api/rewire"
        || path == "/api/rewire/earn"
        || path == "/api/rewire/spend"
}

pub async fn handle(mut req: Request, env: Env) -> Result<Response> {
    let method = req.method();
    let path = req.path();

    match (method, path.as_str()) {
        (Method::Get, "/api/me") => me(&req, &env),
        (Method::Post, "/api/dev/login") => dev_login(&env),
        (Method::Post, "/api/dev/logout") => dev_logout(&env),
        (Method::Get, "/api/test/notes") => notes_list(&req, &env).await,
        (Method::Post, "/api/test/notes") => notes_create(&mut req, &env).await,
        (Method::Delete, path) if path.starts_with("/api/test/notes/") => {
            let id = &path["/api/test/notes/".len()..];
            notes_delete(&req, &env, id).await
        }
        (Method::Get, "/api/leetcode") => leetcode_state(&req, &env).await,
        (Method::Put, "/api/leetcode/settings") => {
            leetcode_settings(&mut req, &env).await
        }
        (Method::Patch, path) if path.starts_with("/api/leetcode/progress/") => {
            let id = &path["/api/leetcode/progress/".len()..];
            leetcode_progress(&mut req, &env, id).await
        }
        (Method::Delete, path) if path.starts_with("/api/leetcode/progress/") => {
            let id = &path["/api/leetcode/progress/".len()..];
            leetcode_progress_delete(&req, &env, id).await
        }
        (Method::Get, "/api/rewire") => rewire_state(&req, &env).await,
        (Method::Post, "/api/rewire/earn") => {
            rewire_change(&mut req, &env, "/rewire/earn").await
        }
        (Method::Post, "/api/rewire/spend") => {
            rewire_change(&mut req, &env, "/rewire/spend").await
        }
        _ => Response::error("not found", 404),
    }
}

fn me(req: &Request, env: &Env) -> Result<Response> {
    let user = auth::parse_session(env, req.headers()).map(|claims| claims.user.into());
    Response::from_json(&MeResponse { user })
}

fn dev_login(env: &Env) -> Result<Response> {
    if !auth::dev_mode(env) {
        return Response::error("not found", 404);
    }

    let user = SessionUser {
        sub: "dev:local".to_string(),
        email: "dev@local".to_string(),
        name: "Local Dev".to_string(),
        picture: None,
    };
    let token = auth::make_session(env, user.clone())
        .map_err(|error| worker::Error::RustError(error.to_string()))?;
    let cookie = auth::session_cookie(env, &token);

    let mut response = Response::from_json(&MeResponse {
        user: Some(user.into()),
    })?;
    response.headers_mut().set("set-cookie", &cookie)?;
    Ok(response)
}

fn dev_logout(env: &Env) -> Result<Response> {
    let mut response = Response::from_json(&MeResponse { user: None })?;
    if auth::dev_mode(env) {
        response
            .headers_mut()
            .set("set-cookie", &auth::clear_session_cookie(env))?;
    }
    Ok(response)
}

async fn notes_list(req: &Request, env: &Env) -> Result<Response> {
    if !auth::dev_mode(env) {
        return Response::error("not found", 404);
    }

    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    let notes: Vec<Note> = do_json(env, &user.sub, Method::Get, "/notes", None).await?;
    Response::from_json(&NotesResponse { notes })
}

async fn notes_create(req: &mut Request, env: &Env) -> Result<Response> {
    if !auth::dev_mode(env) {
        return Response::error("not found", 404);
    }

    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    let body: NewNote = req.json().await?;
    let text = body.text.trim();

    if text.is_empty() {
        return Response::error("text is required", 400);
    }
    if text.chars().count() > 500 {
        return Response::error("text must be 500 characters or less", 400);
    }

    let payload = serde_json::json!({ "text": text }).to_string();
    let note: Note = do_json(env, &user.sub, Method::Post, "/notes", Some(payload)).await?;
    Response::from_json(&note)
}

async fn notes_delete(req: &Request, env: &Env, id: &str) -> Result<Response> {
    if !auth::dev_mode(env) {
        return Response::error("not found", 404);
    }

    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    if id.is_empty()
        || !id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
    {
        return Response::error("invalid note id", 400);
    }

    delete_do(env, &user.sub, &format!("/notes/{id}")).await
}

async fn leetcode_state(req: &Request, env: &Env) -> Result<Response> {
    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    let state: LeetcodeState = do_json(env, &user.sub, Method::Get, "/leetcode", None).await?;
    Response::from_json(&state)
}

async fn leetcode_settings(req: &mut Request, env: &Env) -> Result<Response> {
    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    let body: SettingsUpdate = req.json().await?;
    let payload = serde_json::to_string(&body)
        .map_err(|error| worker::Error::RustError(error.to_string()))?;
    let saved: SettingsUpdate =
        do_json(env, &user.sub, Method::Put, "/leetcode/settings", Some(payload)).await?;
    Response::from_json(&saved)
}

async fn leetcode_progress(req: &mut Request, env: &Env, id: &str) -> Result<Response> {
    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    let problem_id = match id.parse::<u32>() {
        Ok(id) => id,
        Err(_) => return Response::error("invalid problem id", 400),
    };
    let body: ProgressUpdate = req.json().await?;
    let payload = serde_json::to_string(&body)
        .map_err(|error| worker::Error::RustError(error.to_string()))?;
    let value: serde_json::Value = do_json(
        env,
        &user.sub,
        Method::Patch,
        &format!("/leetcode/progress/{problem_id}"),
        Some(payload),
    )
    .await?;
    Response::from_json(&value)
}

async fn leetcode_progress_delete(req: &Request, env: &Env, id: &str) -> Result<Response> {
    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    let problem_id = match id.parse::<u32>() {
        Ok(id) => id,
        Err(_) => return Response::error("invalid problem id", 400),
    };
    delete_do(
        env,
        &user.sub,
        &format!("/leetcode/progress/{problem_id}"),
    )
    .await
}

async fn rewire_state(req: &Request, env: &Env) -> Result<Response> {
    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    let state: RewireState = do_json(env, &user.sub, Method::Get, "/rewire", None).await?;
    Response::from_json(&state)
}

async fn rewire_change(req: &mut Request, env: &Env, path: &str) -> Result<Response> {
    let Some(user) = current_user(env, req) else {
        return Response::error("sign in required", 401);
    };

    let body: RewardChange = req.json().await?;
    let payload = serde_json::to_string(&body)
        .map_err(|error| worker::Error::RustError(error.to_string()))?;
    let state: RewireState = do_json(env, &user.sub, Method::Post, path, Some(payload)).await?;
    Response::from_json(&state)
}

fn current_user(env: &Env, req: &Request) -> Option<SessionUser> {
    auth::parse_session(env, req.headers()).map(|claims| claims.user)
}

async fn delete_do(env: &Env, user_id: &str, path: &str) -> Result<Response> {
    let response = do_request(env, user_id, Method::Delete, path, None).await?;
    if response.status_code() >= 400 {
        return Response::error("durable object request failed", response.status_code());
    }
    Ok(Response::empty()?.with_status(204))
}

async fn do_json<T: DeserializeOwned>(
    env: &Env,
    user_id: &str,
    method: Method,
    path: &str,
    body: Option<String>,
) -> Result<T> {
    let mut response = do_request(env, user_id, method, path, body).await?;

    if response.status_code() >= 400 {
        return Err(worker::Error::RustError(format!(
            "durable object returned {}",
            response.status_code()
        )));
    }

    response.json().await
}

async fn do_request(
    env: &Env,
    user_id: &str,
    method: Method,
    path: &str,
    body: Option<String>,
) -> Result<Response> {
    let namespace = env.durable_object("USER_STORE")?;
    let stub = namespace.get_by_name(user_id)?;
    let url = format!("https://user-store{path}");

    let request = if let Some(body) = body {
        let mut init = RequestInit::new();
        init.with_method(method)
            .with_body(Some(worker::wasm_bindgen::JsValue::from_str(&body)));

        let headers = Headers::new();
        headers.set("content-type", "application/json")?;
        init.with_headers(headers);

        Request::new_with_init(&url, &init)?
    } else {
        Request::new(&url, method)?
    };

    stub.fetch_with_request(request).await
}
