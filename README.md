# amithshettya.github.io

Personal site, written in Rust.

- **UI:** Leptos 0.8, SSR + WASM hydration
- **Server:** `leptos_axum` (local SSR server)
- **Content:** `src/data/posts.json`, categories in `src/data.rs`
- **Styles:** `assets/app.css` plus `assets/accepted.css`

## Run

```bash
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
cargo install wasm-bindgen-cli --version 0.2.130 --locked

cargo leptos serve --release   # http://127.0.0.1:4174
```

Production build:

```bash
cargo leptos build --release   # output in target/site
```

## Deployment status

This repository currently builds and runs as a local SSR app. The Cloudflare
Workers entrypoint (`worker` + `leptos_axum` with the `axum`/`http` features) and
the CI deploy workflow are not wired yet. There is intentionally no `wrangler.toml`
until that cutover happens.
