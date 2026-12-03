# Notion Design Principles

Source: "Behind The Scenes Of Notion's INSANE Design (w. Notion Team)", Enrico Tartarotti.
https://www.youtube.com/watch?v=b00sgRR_Vc0

These are the product and interaction principles the Notion team describes in the video. Each principle is followed by how this website applies it.

## 1. Expose composable primitives

Notion ships generic building blocks such as databases, lists, toggles, boards, and links. Users assemble the specialized tool.

Website application: not applicable. This is a fixed portfolio, not a construction kit. Do not invent configurable sections to imitate Notion.

## 2. Guide the blank canvas

Flexibility creates blank-canvas paralysis. Notion adds templates, generators, and guided starting points.

Website application: every empty view must explain what belongs there and offer one next action. An empty blog category must not say only "No posts found."

## 3. Treat simplicity versus power as a dial

More options increase capability and confusion. More plain language increases comprehension and reduces precision. Choose the point on the dial per feature.

Website application: content pages stay fixed. Tool pages expose only the controls for the current task.

## 4. Design for segments, not the average user

Notion designs for residents, gardeners, builders, and architects. The average-user cockpit fits no one.

Website application: recruiters scan the home page, engineers read the blog, and tool users need dense numeric layouts. Optimize each surface for its actual reader.

## 5. Unify duplicate concepts

Notion Mail collapsed pin, star, flag, label, and folders into one customizable label.

Website application: one label per action, one accent per meaning, one radius token, one easing system. Do not add a second control that does the same job.

## 6. Design in code

A menu is a rectangle in Figma. In code it is focus, keyboard behavior, scroll padding, hover, submenus, escape handling, and timing.

Website application: interaction states must exist in `assets/app.css`, not only in a mock. Build and test the running page.

## 7. Prototype then kill

Notion Mail built a chat-style inbox and a database-style email table, then dropped both after living with them.

Website application: process rule. Keep alternatives in commit history. Do not ship two competing layouts.

## 8. Sweat invisible details

The video's examples include checkbox hit areas, safe triangles for submenus, arrow-key autoscroll padding, tabular numbers, deliberate list indentation, corner radii that follow selection, and stable icon alignment.

Website application:

- `font-variant-numeric: tabular-nums` on counts, dates, ratings, timers, and balances.
- `text-wrap: balance` on headings and `text-wrap: pretty` on prose.
- `scroll-margin-block-start` on prose headings.
- `scrollbar-gutter: stable` on the root.
- `overscroll-behavior: contain` on the drawer.
- `text-underline-offset` and `text-decoration-thickness` on prose links.
- `forced-colors` focus ring.

## 9. Build for yourself

Notion Mail uses a dense default because its founders are power users.

Website application: default density reflects the author's reading and tool use. Do not pad the page to look busy.

## 10. Constrain open-ended features

Auto Label started as an open prompt sandbox. Users could not see the boundaries, so Notion narrowed it to labeling and added suggestions and one-click buttons.

Website application: tools show the current task, not every possible configuration. No open-ended playground without a clear default path.

## 11. Empty states teach

A new database shows five placeholder rows so the user can see what it can become.

Website application: use a structured empty state with a title, an explanation, and a next action. Reuse the same empty-state structure for tools and blog views.

## 12. Consistency beats novelty

List behavior, keyboard behavior, icon alignment, and menu behavior follow stable rules.

Website application: shared tokens for radius, easing, color, focus, and spacing. New components reuse existing classes before adding new ones.

## 13. Simplicity is expensive

Every view, option, and feature pulls the product back toward complexity.

Website application: new features must reuse tokens and existing components. Delete a rule when it stops changing behavior.

## 14. Care is felt

Users sense accumulated care more than any single detail.

Website application: details accumulate. No single decorative flourish substitutes for consistent spacing, type, and interaction behavior.
