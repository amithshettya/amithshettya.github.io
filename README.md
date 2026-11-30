# amithshettya.github.io

Personal site, written in Rust.

- **UI:** Leptos 0.8, SSR + WASM hydration
- **Local server:** `leptos_axum` on Tokio
- **Edge:** `workers-rs` `fetch` entrypoint (`src/edge.rs`)
- **Content:** `src/data/posts.json`, categories in `src/data.rs`
- **Styles:** `assets/app.css`

## Run locally

Full stack with the Worker, Durable Object, and mock Google login:

```bash
bash scripts/dev.sh
# http://127.0.0.1:8787/tools
```

UI-only development without the Worker API:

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

## Local Durable Object test

The `UserStore` Durable Object can be tested locally with `wrangler dev`, which
runs Miniflare on this machine:

```bash
bash scripts/dev.sh
```

Then open:

```
http://127.0.0.1:8787/dev/do
```

The page signs in with a local dev session, writes notes to the Durable Object
via the Worker API, and lists them back. Notes persist across page reloads and
`wrangler dev` restarts; local data lives in `.wrangler/state`.

No Google or Cloudflare account is needed for this local test. `scripts/dev.sh`
creates `.dev.vars` with `DEV_AUTH_MODE=1` and a local `AUTH_SECRET`. The
`/api/dev/*` endpoints and `/dev/do` page return 404 unless `DEV_AUTH_MODE=1`.

To reset local Durable Object storage:

```bash
rm -rf .wrangler/state
```

## Tools

The local tools are available at:

- `http://127.0.0.1:8787/tools`
- `http://127.0.0.1:8787/tools/leetcode`
- `http://127.0.0.1:8787/tools/rewire`

Sign in with the local mock Google flow. Data is stored per user in the
`UserStore` Durable Object.

The Leetcode ELO tracker uses the public problem-rating dataset from
[`zerotrac/leetcode_problem_rating`](https://github.com/zerotrac/leetcode_problem_rating).
The generated catalog is `assets/leetcode-problems.json`.

## Tool style

The tool pages use the editorial style by default. The other samples remain
available for comparison with `?tool-style=open` or
`?tool-style=transparent`.

## Preview harness

`scripts/preview.py` renders local pages to screenshots and text so page
changes can be reviewed without manually opening a browser. It uses the
installed Google Chrome through Playwright and exercises the local mock Google
login automatically.

```bash
python3 scripts/preview.py
```

Results go to `.screenshots/`, ignored by git. By default it captures both tool
pages in light and dark themes at desktop and mobile sizes.

Examples:

```bash
python3 scripts/preview.py --path /tools/leetcode --theme dark --device desktop
python3 scripts/preview.py --path /tools/leetcode --no-login --wait-selector .tool-auth-card
python3 scripts/preview.py --path /tools/leetcode --click '.tool-toolbar-right .tool-btn-primary'
```

The harness also writes a text dump of `main` next to each screenshot.

## Deploy to Cloudflare Workers

The deploy process is provider-agnostic:

```bash
bash scripts/cf-build.sh
npx --yes wrangler@4 deploy
```

`wrangler.toml` defines:

- Worker name: `amithshetty-dev`
- `main = "build/index.js"` — output of `worker-build`
- `[assets] directory = "./target/site"` — client WASM, CSS, favicons, resume
- `USER_STORE` Durable Object binding
- `v1` SQLite Durable Object migration
- Custom domain route for `amithshetty.dev`

### One-time production setup

#### 1. Cloudflare Worker secrets

Set these on the Worker once. They persist across normal deploys:

```bash
npx wrangler secret put GOOGLE_CLIENT_ID
npx wrangler secret put GOOGLE_CLIENT_SECRET
openssl rand -hex 32 | npx wrangler secret put AUTH_SECRET
```

Do **not** add `DEV_AUTH_MODE` or `GOOGLE_MOCK` in production.

#### 2. Google OAuth client

Create a **Web application** OAuth client in Google Cloud and add:

```text
https://amithshetty.dev/auth/google/callback
```

For local real-Google testing, also add:

```text
http://127.0.0.1:8787/auth/google/callback
http://localhost:8787/auth/google/callback
```

Local testing uses the mock Google flow, so these local redirects are optional.

#### 3. Durable Object migration

The `UserStore` binding and `v1` migration are already in `wrangler.toml`.
`wrangler deploy` applies the migration. Do not remove the migration block after
deploying.

### GitLab CI

The repository includes `.gitlab-ci.yml`. Pushing to the default branch runs:

1. `bash scripts/cf-build.sh`
2. `npx --yes wrangler@4 deploy`

Add these GitLab **Settings → CI/CD → Variables** as masked/protected variables:

| Variable | Where to get it |
|---|---|
| `CLOUDFLARE_API_TOKEN` | Cloudflare dashboard → My Profile → API Tokens → Create Token (Workers Scripts: Edit, Account Settings: Read) |
| `CLOUDFLARE_ACCOUNT_ID` | Cloudflare dashboard → Workers & Pages → Account ID |

The Google OAuth secrets stay in Cloudflare, not GitLab.

### GitHub Actions (optional)

The previous GitHub Actions workflow file is not present in this checkout. If
you also deploy through GitHub, create a workflow that runs the same two
commands (`bash scripts/cf-build.sh` and `npx --yes wrangler@4 deploy`) with the
two Cloudflare repository secrets above.

### Workers Builds in the Cloudflare dashboard (optional)

You can let Cloudflare build on push instead of a CI runner:

- Branch: `master`
- Build command: `bash scripts/cf-build.sh`
- Deploy command: `npx --yes wrangler@4 deploy`
- Root directory: `/`

Workers Builds does not ship Rust, so `scripts/cf-build.sh` installs the
toolchain and build tools itself.

### Custom domain

1. Make sure `amithshetty.dev` is an active Cloudflare zone.
2. The Worker config includes:

   ```toml
   [[routes]]
   pattern = "amithshetty.dev"
   custom_domain = true
   ```

3. `wrangler deploy` creates the DNS record and certificate for the custom
   domain.

## Production checklist

- [ ] `GOOGLE_CLIENT_ID`, `GOOGLE_CLIENT_SECRET`, and `AUTH_SECRET` set as Worker secrets
- [ ] Production Google redirect URI registered
- [ ] `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` set in GitLab
- [ ] `wrangler.toml` still contains the `USER_STORE` binding and `v1` migration
- [ ] Custom domain active in Cloudflare
- [ ] Local mock auth disabled in production (`DEV_AUTH_MODE` unset)

## Known gaps

- No automated test suite yet.
- No rate limiting on public sign-in or API requests.
- No account data export/delete UI.
- `assets/leetcode-problems.json` is a snapshot of the rating dataset; refresh it
  manually when you want newer ratings.
- Reward timers persist in the browser’s localStorage; they are per-browser, not
  synced across devices until the timer completes.
