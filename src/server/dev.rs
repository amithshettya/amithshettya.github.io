use worker::{Env, Request, Response, Result};

use super::auth;

pub async fn handle(_req: Request, env: Env) -> Result<Response> {
    if !auth::dev_mode(&env) {
        return Response::error("not found", 404);
    }

    Response::from_html(include_str!("../../assets/dev-do.html"))
}
