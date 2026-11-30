#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

# Local-only auth. `wrangler dev` runs Miniflare on this machine, so no Google
# OAuth client or Cloudflare login is required. The dev login endpoint is only
# enabled when DEV_AUTH_MODE=1.
if [[ ! -f .dev.vars ]]; then
  echo "[dev] creating .dev.vars with a local AUTH_SECRET"
  printf 'DEV_AUTH_MODE=1\nAUTH_SECRET=%s\n' "$(openssl rand -hex 32)" > .dev.vars
fi

export LEPTOS_OUTPUT_NAME=site
export LEPTOS_SITE_ROOT=target/site
export LEPTOS_SITE_PKG_DIR=pkg

echo "[dev] client assets"
cargo leptos build --release --frontend-only

echo "[dev] worker (including UserStore Durable Object)"
worker-build --release --features worker

echo "[dev] starting wrangler dev"
echo "[dev] test page: http://127.0.0.1:8787/dev/do"
WRANGLER_SEND_METRICS=false npx --yes wrangler@4 dev
