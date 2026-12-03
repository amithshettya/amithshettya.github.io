# Design Specification - amithshettya.github.io

Personal portfolio and blog for Amith Shetty, Software Engineer.

---

## Sources

This specification reflects the current code and two reference documents:

- `design.principles.md`: physical design principles from "The LIES That Make Hardware ACTUALLY Work"
- `notion.md`: product and interaction principles from "Behind The Scenes Of Notion's INSANE Design"

---

## Design Principles

- **Content-first**: typography and spacing optimize for readability
- **Clean workspace**: a subtle grid suggests an engineering notebook without competing with content
- **Low visual noise**: restrained palette, minimal decoration
- **Dark mode native**: designed for light and dark from the start
- **Fixed palette**: interaction and layout work does not change the colors. The dark theme stays blackish.

### Physical Interaction Principles

- **Curvature continuity**: large surfaces use `corner-shape: squircle` where supported so curvature eases in and out. Unsupported engines keep `border-radius`.
- **Engineered press curve**: every pressable surface has an `:active` state. Press is fast and sharp, release is slower and softer.
- **Material honesty**: matte paper over a grid. No glossy gradients or heavy glassmorphism.
- **Motion has an origin**: a surface grows from the control or edge that produced it. Fixed controls respect safe-area insets.
- **Tradeoffs are explicit**: motion stays behind `prefers-reduced-motion: reduce`. Detail does not cost legibility.

### Product Principles

| Principle | Application |
|---|---|
| Composable primitives | Not applicable. The site is a fixed portfolio, not a construction kit. |
| Guide the blank canvas | Empty views explain what belongs there and offer a next action. |
| Simplicity is a dial | Content pages stay fixed. Tools expose only the controls for the current task. |
| Design for segments, not the average | Recruiters scan the home page, engineers read the blog, tool users get dense numbers. |
| Unify duplicate concepts | One label per action, one accent per meaning, one radius token. |
| Design in code | Interaction states live in `assets/app.css`, not only in a mock. |
| Prototype then kill | Alternatives stay in commit history. Do not ship two competing layouts. |
| Sweat invisible details | Tabular numbers, balanced headings, pretty prose, scroll margins, safe areas. |
| Build for yourself | Default density reflects the author's reading and tool use. |
| Constrain open-ended features | Tools show the current task, not every possible configuration. |
| Empty states teach | `.empty-state` explains the missing content and links to the full list. |
| Consistency beats novelty | Shared tokens for radius, easing, color, focus, and spacing. |
| Simplicity is expensive | New features reuse tokens and existing components. |
| Care is felt | Details accumulate. No single flourish substitutes for them. |

---

## Colors

### Light Theme

| Token | Value | Usage |
|---|---|---|
| `--color-ground` | `#FFFFFF` | Page background, card backgrounds |
| `--color-grid-line` | `#EEF3FB` | Background grid lines, subtle borders |
| `--color-grid-strong` | `#C9D6EE` | Borders, separators, input borders |
| `--color-ink` | `#13213C` | Primary text, headings |
| `--color-ink-soft` | `#54607A` | Secondary text, captions, sidebar links, metadata |
| `--color-accent` | `#1B3FA0` | Links, active states, brand color |
| `--color-red` | `#D6435B` | Eyebrow labels, badges |
| `--color-paper-edge` | `#EEF2FA` | Inline code backgrounds, subtle surfaces |
| `--color-terminal` | `#0e1a30` | Code block backgrounds |

### Dark Theme

| Token | Value | Usage |
|---|---|---|
| `--color-dark-ground` | `#121212` | Page background |
| `--color-dark-grid-line` | `#181818` | Background grid lines |
| `--color-dark-grid-strong` | `#2e2e2e` | Borders, separators |
| `--color-dark-ink` | `#f2f2f2` | Primary text, headings |
| `--color-dark-ink-soft` | `#a0a0a0` | Secondary text, captions |
| `--color-dark-accent` | `#8ab4f8` | Links, active states |
| `--color-dark-red` | `#fb7185` | Eyebrow labels, badges |
| `--color-dark-paper-edge` | `#1e1e1e` | Inline code backgrounds |

### Color Semantics

| Color | Meaning |
|---|---|
| Accent (blue) | Interactive elements, links, active states |
| Red | Decorative emphasis, eyebrow labels, badges |
| Ink | Primary content |
| Ink-soft | Supporting content, metadata |

### Color Rules

- The palette is fixed. Do not change color tokens for layout, motion, or component work.
- Dark cards use `#1b1b1b` with a `#3a3a3a` border. Later rules override the translucent inner-card fill.
- The dark theme is near-black, not slate. Do not reintroduce blue-grey dark surfaces.
- No glossy gradients, no heavy glassmorphism, no high-contrast bevels.

---

## Typography

### Font Families

| Token | Stack | Usage |
|---|---|---|
| `--font-serif` | `"Satoshi", ui-sans-serif, system-ui, sans-serif` | Body text, prose, headings |
| `--font-grotesk` | `"Space Grotesk", ui-sans-serif, system-ui, sans-serif` | UI, nav, labels, buttons, sidebar |
| `--font-mono` | `"JetBrains Mono", ui-monospace, monospace` | Code, reading time, counts, version badges |
| `--font-hand` | `"Caveat", "Segoe Print", cursive` | The name span in the hero (`.hero-name`) |

### Type Scale

| Element | Font | Size | Weight | Line-height | Notes |
|---|---|---|---|---|---|
| Body | Satoshi | 18px | 400 | 1.6 | |
| Hero heading | Satoshi | `clamp(44px, 6.5vw, 72px)` | 500 | 1.02 | letter-spacing: -0.01em. `.hero-name` uses Caveat. |
| Page heading | Satoshi | `clamp(44px, 6.5vw, 72px)` | 500 | 1.02 | letter-spacing: -0.01em |
| Section heading | Satoshi | `clamp(30px, 4.5vw, 42px)` | 500 | 1 | letter-spacing: -0.005em |
| Section number | Space Grotesk | `clamp(64px, 10vw, 96px)` | 300 | 1 | color: grid-strong, decorative |
| Eyebrow | Satoshi | 18px | 600 | - | color: red. Class `.eyebrow-hand-sm` is legacy. |
| Lede | Satoshi | 19px | 400 | 1.6 | max-width: 30em |
| Nav link | Space Grotesk | 14.5px | 400 | - | color: ink-soft |
| Sidebar group label | Space Grotesk | 12.5px | 500 | - | uppercase, letter-spacing: 0.06em |
| Category name | Space Grotesk | 13.5px | 400 | - | |
| Subpost link | Space Grotesk | 13px | 400 | 1.4 | |
| Ghost CTA | Space Grotesk | 15px | 500 | - | color: accent, border-bottom: 1.5px |
| Badge | Space Grotesk | 11px | 500 | - | uppercase, letter-spacing: 0.1em |
| Pill | Space Grotesk | 13px | 500 | - | Blog filters use 14px |
| Pill count | JetBrains Mono | 11px | 400 | - | opacity: 0.65, tabular numbers |
| Star CTA | Space Grotesk | 14px | 500 | - | |
| Reading time | JetBrains Mono | 12px | 400 | - | tabular numbers |
| Prose body | Satoshi | 17px | 400 | 1.7 | |
| Prose h2 | Satoshi | 28px | 400 | - | italic, border-top separator, letter-spacing: -0.01em |
| Prose h3 | Space Grotesk | 19px | 600 | - | |
| Inline code | JetBrains Mono | 0.85em | - | - | |
| Code block | JetBrains Mono | 14px | - | 1.7 | |
| Marquee tag | JetBrains Mono | 14px | - | - | |

### Type Rules

- `text-wrap: balance` on headings.
- `text-wrap: pretty` on paragraphs.
- `scroll-margin-block-start: 24px` on prose headings.
- `text-underline-offset: 2px` and `text-decoration-thickness: 1px` on prose links.
- `font-variant-numeric: tabular-nums` on counts, dates, ratings, timers, and balances.

---

## Spacing

### Layout Tokens

| Token | Value |
|---|---|
| Grid unit (`--cell`) | 28px |
| Content max-width | 1080px |
| Wrap padding (desktop) | 32px |
| Wrap padding (mobile <=720px) | 22px |
| Sidebar width | 256px |
| Sidebar padding | `1.8rem` |

### Interaction Tokens

| Token | Value | Usage |
|---|---|---|
| `--radius-card` | `6px` | Card and control radius |
| `--press-shift` | `1px` | Rest to pressed displacement |
| `--press-duration` | `70ms` | Press transition |
| `--release-duration` | `180ms` | Release transition |
| `--ease-press` | `cubic-bezier(.2, 0, 0, 1)` | Press easing |
| `--ease-release` | `cubic-bezier(.4, 0, .2, 1)` | Release easing |

### Section Spacing

| Context | Value |
|---|---|
| Hero bottom margin | 64px |
| Section vertical margin | 80px top, 64px bottom |
| Section heading bottom margin | 24px |
| CTA row gap | 12px |
| Main content padding | 32px |

---

## Background

### Grid Pattern

- 28px x 28px grid rendered as `linear-gradient` on `body`
- Light theme: `#EEF3FB` lines on `#FFFFFF`
- Dark theme: `#181818` lines on `#121212`
- Radial gradient overlay at the top for hero readability
- `scrollbar-gutter: stable` on the root prevents width jumps

---

## Layout System

### Root Layout

- Flexbox row: sidebar (256px, shrink-0) plus main content (flex-1, max-width 1080px)
- Sidebar is a sticky left panel with navigation, blog categories, and expandable subposts
- Main is a centered content area with padding

### Page Templates

- **Home**: hero section and featured blog posts list
- **About**: prose content with a technology marquee
- **Blog index**: category filter pills and a post card list
- **Blog post**: prose content with previous and next navigation

---

## Components

### Cards

- Semi-transparent white background: `rgba(255,255,255,0.6)`
- 1px `grid-strong` border, `var(--radius-card)` radius
- `corner-shape: squircle` where supported, for G2 continuity
- Backdrop blur: 1px
- Layered near and far shadow
- Hover: border turns accent, lift to `translateY(-2px)`
- Press: settle to `translateY(0)` with a tighter shadow, 70ms
- Dark theme: `#1b1b1b` background, `#3a3a3a` border

### Featured Card

- Padding: 24px
- Same surface and interaction rules as a regular card

### Sidebar

- Width: 256px
- Right border in `grid-strong`
- Semi-transparent background with backdrop blur
- Expandable categories with chevron rotation
- Active state highlighting
- Navigation links do not close the mobile drawer

### Category Pills

- Full-round pill, 999px radius
- 1px `grid-strong` border
- Hover changes border and text to accent
- Active state uses accent background with white text
- Count uses mono font and tabular numbers

### Ghost CTA

- Accent text
- 1.5px bottom border, accent on hover
- Used for secondary actions and empty-state links

### Star CTA

- Pill shape, 20px radius
- 1px `grid-strong` border
- Inline SVG icon in `currentColor`
- Hover turns border accent and tints the background

### Badge

- Red background, white text
- Full-round, 999px radius
- Uppercase Space Grotesk, 11px

### Press Feedback

- Applies to `.tool-btn`, `.pill`, `.star-cta`, `.ghost-cta`, `.mobile-menu-btn`, `.dark-mode-toggle`
- Press: `translateY(1px) scale(.985)`, 70ms, `cubic-bezier(.2,0,0,1)`
- Release: 180ms, `cubic-bezier(.4,0,.2,1)`
- Cards press to `translateY(0)` with a tighter shadow
- `touch-action: manipulation` removes tap delay
- Disabled under `prefers-reduced-motion: reduce`

### Motion Origin

- Mobile drawer enters from the left edge with `transform-origin: left center`
- Fixed controls use `env(safe-area-inset-top/left/right)`
- New overlays set `transform-origin` to the trigger corner

### Empty State

- Class: `.empty-state`
- Dashed `grid-strong` border, 6px radius, centered text
- `.empty-state-title` names the missing content
- `.empty-state-copy` explains why the view is empty and what to do next
- A `.ghost-cta` link returns to the full list
- Used on the blog for both the all-posts view and filtered categories

### Invisible Details

- `font-variant-numeric: tabular-nums` on counters, dates, ratings, timers, and balances
- `text-wrap: balance` on headings and `text-wrap: pretty` on prose
- `scroll-margin-block-start` on prose headings for direct links
- `scrollbar-gutter: stable` on the root
- `overscroll-behavior: contain` on the drawer
- Forced-colors mode keeps a `CanvasText` focus ring

### Code

- **Inline**: `paper-edge` background, 1px `grid-strong` border, 3px radius
- **Block**: terminal background (`#0e1a30`), light text (`#c9d1d9`), 6px radius

### Marquee

- Auto-scrolling horizontal track of technology tags
- Mono font, accent color
- Pauses on hover
- Gradient fade at both edges

### Dark Mode Toggle

- Fixed top-right
- Sun and moon icon swap
- Writes `localStorage["dark-mode"]` on click
- `aria-pressed` is currently static

### Mobile Menu

- Hamburger button fixed top-left, visible at <=768px
- Sidebar becomes a slide-in drawer with `translateX`
- Overlay backdrop closes the drawer
- Navigation links do not close the drawer

### Skip to Content

- Hidden by default, visible on focus
- Accent background, white text

---

## Responsive Breakpoints

| Width | Changes |
|---|---|
| 768px | Sidebar becomes a fixed overlay drawer. Mobile menu appears. Dark toggle repositions. Pills get larger. Headings center-align. |
| 767px | Main content padding and heading sizes reduce. |
| 720px | Content wrap padding reduces from 32px to 22px. |
| 560px | Grid unit is set explicitly for small screens. |

---

## Interactions and Transitions

| Element | Duration | Property |
|---|---|---|
| Links, buttons, ghost hover | 0.2s | color |
| Cards hover | 0.2s | border-color, box-shadow, transform |
| Press (buttons, pills, CTAs) | 70ms | transform, box-shadow, background-color |
| Release (buttons, pills, CTAs) | 180ms | transform, box-shadow, background-color |
| Card press | 70ms | transform, box-shadow |
| Pills hover | 0.2s | color, border-color, background-color |
| Chevron rotation | 0.2s ease | transform |
| Sidebar open and close | 0.3s ease | transform |
| Sidebar subposts | 0.2s ease | max-height |
| Star CTA hover | 0.15s | color, border-color, background-color |
| Marquee | 25s linear infinite | transform |
| Backdrop filter | 0.2s | - |

---

## Accessibility

| Concern | Implementation |
|---|---|
| Focus visible | `outline: 2px solid var(--color-accent); outline-offset: 3px; border-radius: 2px` |
| Skip link | Hidden `.skip-to-content` anchor, visible on focus |
| Reduced motion | Disables smooth scroll, marquee, and press transforms |
| Keyboard nav | Interactive elements are links or buttons with focus styles |
| Forced colors | `CanvasText` focus outline |

---

## State Management

### Dark Mode (system preference)

- `init_theme` applies `class="dark"` from `prefers-color-scheme` on hydrate
- The toggle flips the class and writes `localStorage["dark-mode"]`
- Initialization does not read the stored value, so the OS preference wins on reload
- `aria-pressed` is static and does not track the class

### Sidebar (Leptos context signal)

- `Layout` provides `RwSignal<bool>` through `provide_context`
- `MobileMenuButton` and `Sidebar` read it with `use_context`
- Toggle updates the signal
- The overlay closes the drawer
- Navigation links do not close the drawer

---

## Content Structure

### Blog Categories (8)

1. Distributed Systems
2. Databases
3. Networking
4. Operating Systems
5. Computer Architecture
6. Economics
7. Physics
8. Math

### Navigation

- Home (`/`)
- About (`/about`)
- Blog (`/blog`)
  - `/blog/:category` (filtered listing)
  - `/blog/:category/:slug` (individual post)
- Tools
  - `/tools/leetcode`
  - `/tools/rewire`
  - `/tools/habits` (alias of rewire)

---

## Technology Stack

| Layer | Technology |
|---|---|
| Framework | Leptos 0.8, SSR plus WASM hydration |
| Language | Rust |
| Routing | `leptos_router` |
| Styling | Hand-written `assets/app.css` with custom tokens |
| Server | Cloudflare Worker (`workers-rs`), Axum for native development |
| Storage | `UserStore` Durable Object with SQLite |
| Deploy | Wrangler 4 via GitHub Actions |

---

## Reference Files

- `design.principles.md`: physical design principles and their CSS application rules
- `notion.md`: product and interaction principles and their application rules
