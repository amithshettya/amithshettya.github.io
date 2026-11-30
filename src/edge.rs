use axum::body::Body;
use leptos::prelude::*;
use leptos_axum::{generate_route_list, LeptosRoutes};
use tower_service::Service;
use worker::{event, Context, Env, HttpRequest, Request};

use crate::server;

#[event(fetch)]
pub async fn fetch(
    req: Request,
    env: Env,
    _ctx: Context,
) -> worker::Result<worker::web_sys::Response> {
    let path = req.path();

    if server::api::handles(&path) {
        let response = server::api::handle(req, env).await?;
        return Ok(response.into());
    }

    if path.starts_with("/api/") {
        return Ok(worker::Response::error("not found", 404)?.into());
    }

    if server::oauth::handles(&path) {
        let response = server::oauth::handle(req, env).await?;
        return Ok(response.into());
    }

    if path == "/dev/do" {
        let response = server::dev::handle(req, env).await?;
        return Ok(response.into());
    }

    if req.method() == worker::Method::Get && path == "/tools" {
        let mut url = req.url()?;
        url.set_path("/tools/leetcode");
        let headers = worker::Headers::new();
        headers.set("location", url.as_str())?;
        let response = worker::Response::builder()
            .with_status(308)
            .with_headers(headers)
            .empty();
        return Ok(response.into());
    }

    if req.method() == worker::Method::Get && path == "/assets/resume.pdf" {
        let mut url = req.url()?;
        url.set_path("/resume.pdf");
        let headers = worker::Headers::new();
        headers.set("location", url.as_str())?;
        let response = worker::Response::builder()
            .with_status(308)
            .with_headers(headers)
            .empty();
        return Ok(response.into());
    }

    if req.method() == worker::Method::Get && path.len() > 1 && path.ends_with('/') {
        let mut url = req.url()?;
        let trimmed = path.trim_end_matches('/').to_string();
        url.set_path(&trimmed);
        let headers = worker::Headers::new();
        headers.set("location", url.as_str())?;
        let response = worker::Response::builder()
            .with_status(308)
            .with_headers(headers)
            .empty();
        return Ok(response.into());
    }

    let req = HttpRequest::try_from(req)?;
    let response = handle(req).await?;
    worker::response_to_wasm(response)
}

async fn handle(req: HttpRequest) -> worker::Result<axum::http::Response<Body>> {
    let conf =
        get_configuration(None).map_err(|error| worker::Error::RustError(error.to_string()))?;
    let leptos_options = conf.leptos_options;
    let routes = generate_route_list(crate::app::App);
    let fallback_options = leptos_options.clone();

    let mut router = axum::Router::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || crate::app::shell(leptos_options.clone())
        })
        .with_state(leptos_options.clone())
        .fallback(leptos_axum::render_app_to_stream(move || {
            crate::app::shell(fallback_options.clone())
        }));

    let req = req.map(Body::new);
    router
        .call(req)
        .await
        .map_err(|error| worker::Error::RustError(error.to_string()))
}
