#!/usr/bin/env bash
set -euo pipefail

# Build the Leptos SSR site and the Cloudflare Worker entrypoint.
# Used by both Workers Builds and GitHub Actions.

if ! command -v cargo >/dev/null 2>&1; then
  echo "[cf-build] installing Rust"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

rustup target add wasm32-unknown-unknown

install_tool() {
  local binary="$1"
  local package="$2"
  if command -v "$binary" >/dev/null 2>&1; then
    return 0
  fi
  if [[ -x /tmp/cargo-binstall ]]; then
    /tmp/cargo-binstall --no-confirm "$package"
  elif command -v cargo-binstall >/dev/null 2>&1; then
    cargo binstall --no-confirm "$package"
  else
    cargo install "$package" --locked
  fi
}

if ! command -v cargo-binstall >/dev/null 2>&1 && [[ ! -x /tmp/cargo-binstall ]]; then
  echo "[cf-build] fetching cargo-binstall (prebuilt binaries, faster than compiling tools)"
  curl -L https://github.com/cargo-bins/cargo-binstall/releases/latest/download/cargo-binstall-x86_64-unknown-linux-musl.tgz \
    | tar xz -C /tmp
fi

install_tool cargo-leptos cargo-leptos@0.3.12
install_tool worker-build worker-build@0.7.5

WASM_BINDGEN_VERSION="$(awk '
  $0 == "name = \"wasm-bindgen\"" { in_package = 1; next }
  in_package && $1 == "version" { gsub(/"/, "", $3); print $3; exit }
' Cargo.lock)"

if ! command -v wasm-bindgen >/dev/null 2>&1 \
  || [[ "$(wasm-bindgen --version | awk '{print $2}')" != "$WASM_BINDGEN_VERSION" ]]; then
  install_tool wasm-bindgen "wasm-bindgen-cli@$WASM_BINDGEN_VERSION"
fi

export LEPTOS_OUTPUT_NAME=site
export LEPTOS_SITE_ROOT=target/site
export LEPTOS_SITE_PKG_DIR=pkg

echo "[cf-build] client assets"
cargo leptos build --release --frontend-only

echo "[cf-build] worker"
worker-build --release --features worker
