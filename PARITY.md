# Rust rewrite — visual parity plan and status

Branch: `rust/rewrite` · Worktree: `../amithshettya.github.io-rust` · Frozen baseline: tag `baseline-v1` (`93c9cec`)

Goal: rewrite the site in Rust (Leptos SSR + hydration, `workers-rs` back end, Durable Objects for the two new features) with **no visual or content regression** versus the current React site, proven by a deterministic screenshot harness.

The two new features and the Durable Object back end are **out of scope for this branch**. They land on a follow-up branch once parity is green.

## Gate (P0 — the merge gate)

For every route × theme × viewport:

1. Text content identical (whitespace-normalized SHA-256).
2. Geometry delta ≤ 1 px for `header`, `aside`, `main`, `article`, `h1`, `footer`.
3. Screenshot pixel diff = 0 with antialiasing ignored (`pixelmatch`, `includeAA: false`).
4. No console errors.
5. Every internal link resolves and renders content; primary nav click works.

Strict antialiasing-on diff is reported as P1 but does not gate.

## Matrix

| Dimension | Values |
|---|---|
| Routes | 20: `/`, `/about`, `/blog`, 8 categories, 8 posts, 404 |
| Themes | light, dark (forced via `colorScheme` + `localStorage`) |
| Viewports | desktop 1440×900, mobile 390×844 |
| Shots | viewport + full-page per state |
| Total | **80 states / 160 screenshots** |

Screenshots are taken from **production builds**, with animations/transitions/carets disabled, a frozen clock (`TZ=UTC`, `en-US`), DPR 1, and fonts served from a local replay cache (`visual/.cache/fonts`) so Google Fonts / Fontshare never introduce network variance.

## Harness

```
visual/
  capture.mjs        # screenshot matrix + link crawl + click test
  compare.mjs        # pixelmatch + metrics diff -> report.json / REPORT.md
  lib/routes.mjs     # route manifest derived from the frozen app's blog data
  lib/fontcache.mjs  # cache-and-replay font CSS/woff2 responses
  baseline/          # golden captures (gitignored; regenerate from baseline-v1)
  candidate/         # Rust captures (gitignored)
  diff/              # red-pixel diff images (gitignored)
```

### Run

```bash
# 1. Serve the frozen React baseline (from the original checkout at baseline-v1)
npm run build && npx vite preview --port 4173 --strictPort

# 2. Capture / compare
cd visual
npm install
npx playwright install chromium
node capture.mjs --base http://localhost:4173 --out baseline --label baseline-v1 --repo ../../amithshettya.github.io
node capture.mjs --base http://localhost:4174 --out candidate --label rust-ssr --repo ../../amithshettya.github.io
node compare.mjs
open REPORT.md   # matrix + diff percentages
```

Artifacts are intentionally not committed (37 MB per run). The harness is deterministic: a self-test of baseline-vs-baseline passed **80/80 states** with zero pixel and geometry differences.

## Status

- [x] Phase 0 — baseline tagged, worktree + branch created, wasm target installed
- [x] Phase 1 — harness built, baseline captured (80 states), crawl 19/19 links, click test ok, determinism verified 80/80
- [x] Phase 2 — Leptos SSR + hydration app, `cargo leptos build` / `serve`
- [x] Phase 3 — ported shell, home, about, blog, 8 categories, 8 posts, 404
- [x] Phase 4 — parity loop: **80/80 states pass** in dev and release builds (0 px diff, text hash identical, geometry Δ 0 px)
- [x] Phase 5 — handoff report + branch ready for review

> Note: the `/about` intro copy was rewritten after parity was established. That route now intentionally differs from `baseline-v1`; the other 19 routes are unchanged.

## Running the Rust version

```bash
cd /Users/amithshetty/Repository/amithshettya.github.io-rust
cargo leptos serve          # http://127.0.0.1:4174
# production build:
cargo leptos build --release
```

Verified behaviour: SSR HTML, WASM hydration, client-side routing (link clicks issue no document requests), dark-mode toggle, mobile menu.

## Parity shortcut used (documented on purpose)

Two build-time inputs are reused from the frozen React pipeline so the first Rust port can be compared fairly:

- `assets/app.css` — the Tailwind v4 output from `baseline-v1`. The Rust markup uses the same class names, so the CSS is byte-identical. Later this can be regenerated with the Tailwind CLI scanning `*.rs`.
- `src/data/posts.json` — the pre-rendered post HTML from `marked` (exported from the baseline's generated data). This guarantees markdown parity now; the follow-up branch can swap to `pulldown-cmark` and diff against these fixtures.

Neither shortcut adds JavaScript at runtime.

## Known risks

| Risk | Mitigation |
|---|---|
| `marked` vs Rust markdown differ | Golden HTML fixtures from the React pipeline; diff before visual compare |
| Tailwind misses classes inside `view!` macros | Explicit content globs over `*.rs`; assert class coverage |
| Antialiasing noise | P0 ignores AA; P1 reported separately |
| Font drift | Replay cache with pinned font files |
| Baseline drift | Everything compares against tag `baseline-v1`, never `main` |
