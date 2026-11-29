use axum::body::Body;
use leptos::prelude::*;
use leptos_axum::{generate_route_list, LeptosRoutes};
use tower_service::Service;
use worker::{event, Context, Env, HttpRequest, Request};

#[event(fetch)]
pub async fn fetch(
    req: Request,
    env: Env,
    _ctx: Context,
) -> worker::Result<worker::web_sys::Response> {
    let req = HttpRequest::try_from(req)?;
    let response = handle(req, env).await?;
    worker::response_to_wasm(response)
}

async fn handle(req: HttpRequest, _env: Env) -> worker::Result<axum::http::Response<Body>> {
    let conf =
        get_configuration(None).map_err(|error| worker::Error::RustError(error.to_string()))?;
    let leptos_options = conf.leptos_options;
    let routes = generate_route_list(crate::app::App);

    let mut router = axum::Router::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || crate::app::shell(leptos_options.clone())
        })
        .with_state(leptos_options.clone())
        .fallback(leptos_axum::render_app_to_stream(crate::app::App));

    let req = req.map(Body::new);
    router
        .call(req)
        .await
        .map_err(|error| worker::Error::RustError(error.to_string()))
}
