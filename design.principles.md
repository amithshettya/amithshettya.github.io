# Design Principles

Source: "The LIES That Make Hardware ACTUALLY Work", Enrico Tartarotti.
https://www.youtube.com/watch?v=wLIgrGAIRsE

These are the physical-product principles from the video. Each principle is followed by how this website applies it. The existing color palette is intentionally preserved.

## 1. Curvature continuity

G0 is a chamfer. G1 is a circular arc. G2 eases curvature in and out. G3 removes corners from the curvature graph itself.

Most interfaces use G1 `border-radius`, which jumps from a straight edge to constant curvature. Large surfaces should use a G2 superellipse where the browser supports it.

Website application:

- Keep `--radius-card` as the single radius token.
- Apply `corner-shape: squircle` behind `@supports` to cards, primary controls, stats, auth surfaces, wallet surfaces, and question rows.
- Keep the existing `border-radius` as the fallback.
- Do not apply squircle to full-round pills.

## 2. Engineer the press curve

A good button climbs in force, buckles, and drops. That cliff is the tactile ratio. Hover color is not feedback.

Website application:

- Every pressable surface has an `:active` state.
- Press is fast and sharp: 70ms, `cubic-bezier(.2, 0, 0, 1)`.
- Release is slower and softer: 180ms, `cubic-bezier(.4, 0, .2, 1)`.
- Buttons move down 1px and scale slightly.
- Cards settle from the hover lift and tighten the shadow instead of scaling.
- Add `touch-action: manipulation` to remove tap delay.

## 3. Material honesty

Glossy molded plastic exposes flow lines and drying imperfections. Matte surfaces hide variance. Metal feels premium through effusivity, not color.

Website application:

- The surface story is matte paper over a grid.
- Keep translucent card fills, 1px borders, and layered low-contrast shadows.
- Do not add large glossy gradients, heavy glassmorphism, or high-contrast bevels.
- Keep the existing palette. Light and dark colors are not part of this change.

## 4. Fuse motion to its origin

The Pixel volume animation emerges from the physical volume rocker. The Dynamic Island turns a hardware cutout into software.

Website application:

- A surface grows from the control or edge that produced it.
- Set `transform-origin` on the drawer and future overlays.
- Use `env(safe-area-inset-*)` for fixed controls.
- Do not animate a panel from the center of the screen unless the trigger is the screen.

## 5. Make tradeoffs explicit

Every hardware choice trades feel against cost and lifespan. Interface choices trade detail against noise, motion against accessibility, and expressiveness against simplicity.

Website application:

- All motion stays behind `prefers-reduced-motion: reduce`.
- Shadows stay low-contrast in both themes.
- Detail must not cost legibility.
- A new effect must earn its place against render cost and accessibility.

## Implementation checklist

- `--radius-card`, `--press-shift`, `--press-duration`, `--release-duration`, `--ease-press`, `--ease-release` live in `:root`.
- `corner-shape` is progressive enhancement only.
- Press states cover `.tool-btn`, `.pill`, `.star-cta`, `.ghost-cta`, `.mobile-menu-btn`, and `.dark-mode-toggle`.
- Cards and question rows have a separate press treatment.
- The drawer and fixed controls respect safe areas.
- Reduced motion disables press transforms and timing.
- No palette, typography, content, or layout changes are introduced by this document.
