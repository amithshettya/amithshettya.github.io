# amithshetty.dev

Personal site and small tools, written in Rust.

- **UI:** Leptos 0.8, SSR + WASM hydration
- **Runtime:** Cloudflare Workers (`workers-rs`)
- **Storage:** one SQLite-backed `UserStore` Durable Object per Google user
- **Auth:** Google OAuth with signed session cookies

## Codebase

| Path | Purpose |
|---|---|
| `src/app.rs` | Routes, layout, home/about/blog pages |
| `src/components.rs` | Shared site components |
| `src/tools/` | Leetcode ELO and Reward rewire pages |
| `src/tools/leetcode.rs` | Problem catalog, filters, progress chart, solved/revised actions |
| `src/tools/rewire.rs` | Focus/Devour timers and reward ledger |
| `src/server/` | Worker entry, auth, API, Durable Object store |
| `src/data/` | Blog post data |
| `assets/app.css` | Site and tool styles |
| `assets/leetcode-problems.json` | Snapshot of the Leetcode rating dataset |
| `scripts/dev.sh` | Full local stack |
| `scripts/preview.py` | Screenshot/text preview harness |
| `scripts/cf-build.sh` | Production build used by CI |
| `wrangler.toml` | Worker, assets, Durable Object binding, custom domain |

## Local development

Full stack with the Worker, Durable Object, and mock Google login:

```bash
bash scripts/dev.sh
# http://127.0.0.1:8787/tools
```

No Google or Cloudflare credentials are needed locally. `scripts/dev.sh` creates
`.dev.vars` with a local `AUTH_SECRET` and `DEV_AUTH_MODE=1`.

Useful commands:

```bash
# reset local Durable Object data
rm -rf .wrangler/state

# capture screenshots/text for review (requires Playwright + Chrome)
python3 scripts/preview.py

# UI only, without the Worker API
cargo leptos serve --release   # http://127.0.0.1:4174
```

## Deployment

Build and deploy:

```bash
bash scripts/cf-build.sh
npx --yes wrangler@4 deploy
```

### Configure once

**1. Google OAuth**

Create a Google Cloud **Web application** OAuth client and add:

```text
https://amithshetty.dev/auth/google/callback
```

For local real-Google testing, also add:

```text
http://127.0.0.1:8787/auth/google/callback
http://localhost:8787/auth/google/callback
```

**2. Cloudflare Worker secrets**

Set these on the Worker. They persist across deploys:

```bash
npx wrangler secret put GOOGLE_CLIENT_ID
npx wrangler secret put GOOGLE_CLIENT_SECRET
openssl rand -hex 32 | npx wrangler secret put AUTH_SECRET
```

Do **not** set `DEV_AUTH_MODE` or `GOOGLE_MOCK` in production.

**3. GitHub Actions secrets**

Add these as repository secrets:

| Secret | Where to get it |
|---|---|
| `CLOUDFLARE_API_TOKEN` | Cloudflare → My Profile → API Tokens → Workers Scripts: Edit, Account Settings: Read |
| `CLOUDFLARE_ACCOUNT_ID` | Cloudflare → Workers & Pages → Account ID |

The Google secrets stay in Cloudflare, not GitHub.

### Deploy

Pushing to `master` on GitHub runs `.github/workflows/deploy.yml`:

1. `bash scripts/cf-build.sh`
2. `npx --yes wrangler@4 deploy`

You can also run the workflow manually from the GitHub Actions tab.

The `USER_STORE` Durable Object binding and `v1` SQLite migration are already in
`wrangler.toml`. Keep the migration block after the first deploy.

The custom domain is configured in `wrangler.toml`:

```toml
[[routes]]
pattern = "amithshetty.dev"
custom_domain = true
```

## Notes

- `assets/leetcode-problems.json` is a snapshot of
  [`zerotrac/leetcode_problem_rating`](https://github.com/zerotrac/leetcode_problem_rating).
- Reward timers persist in browser localStorage while running and write to the
  Durable Object only when they complete.
- Leetcode progress stores only the current solved/revised timestamps.
- There is currently no automated test suite or rate limiting.
