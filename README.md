# amithshettya.github.io

Personal site, written in Rust.

- **UI:** Leptos 0.8, SSR + WASM hydration
- **Local server:** `leptos_axum` on Tokio
- **Edge:** `workers-rs` `fetch` entrypoint (`src/edge.rs`)
- **Content:** `src/data/posts.json`, categories in `src/data.rs`
- **Styles:** `assets/app.css`

## Run locally

```bash
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --locked
cargo install wasm-bindgen-cli --version 0.2.130 --locked

cargo leptos serve --release   # http://127.0.0.1:4174
```

Production build (static assets + local server):

```bash
cargo leptos build --release   # output in target/site
```

## Deploy to Cloudflare Workers

The Worker build is:

```bash
bash scripts/cf-build.sh
npx wrangler deploy
```

`wrangler.toml` defines:

- `main = "build/index.js"` — output of `worker-build`
- `[assets] directory = "./target/site"` — client WASM, CSS, favicons, resume

The `name` in `wrangler.toml` (`personal-website`) must match the Worker name in
the Cloudflare dashboard.

### GitHub Actions

`.github/workflows/deploy.yml` builds on every push to `master` and deploys with
`cloudflare/wrangler-action`. Add two repository secrets:

| Secret | Where to get it |
|---|---|
| `CLOUDFLARE_API_TOKEN` | Cloudflare dashboard → My Profile → API Tokens → Create Token (Workers Scripts: Edit, Account Settings: Read) |
| `CLOUDFLARE_ACCOUNT_ID` | Cloudflare dashboard → Workers & Pages → Account ID |

### Workers Builds (dashboard)

If you prefer Cloudflare to build on push, set:

- Branch: `master`
- Build command: `bash scripts/cf-build.sh`
- Deploy command: `npx wrangler deploy`
- Root directory: `/`

Workers Builds does not ship Rust, so `scripts/cf-build.sh` installs the
toolchain and the prebuilt build tools itself.

### Custom domain

1. Make sure the domain is an active Cloudflare zone (nameservers at your
   registrar point to Cloudflare).
2. Worker → **Settings → Domains & Routes → Add → Custom Domain**.
3. The canonical domain is set in `wrangler.toml`:

   ```toml
   [[routes]]
   pattern = "amithshetty.dev"
   custom_domain = true
   ```

   `wrangler deploy` creates the DNS record and certificate. The domain must be
   an active Cloudflare zone first.

4. To also serve `www.amithshetty.dev`, add a second `[[routes]]` block and a
   redirect rule for the canonical hostname.
