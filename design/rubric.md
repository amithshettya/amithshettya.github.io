# Design rubric — fixed per round

Every page is judged on the same seven dimensions. A proposal has to point at either a measurement or a visible defect; "looks nicer" is not a reason.

| Dimension | Questions | Measured how |
|---|---|---|
| Alignment | Do text, cards, and section edges share one vertical line? Does the background grid agree with the content box? | Bounding boxes vs main padding; grid cell size vs content offset |
| Spacing | How many distinct gaps exist? Do they sit on a 4/8px scale? | Sibling margins, padding, section rhythm |
| Typography | Is the reading measure comfortable? Are line-height, font sizes, and weights consistent? | Characters per line, line-height ratio, distinct sizes |
| Hierarchy | Does the eye land on the title, then the lede, then the content? | Heading scale, accent usage |
| Contrast | Can every text style be read on its background? | WCAG ratio for body, muted, accent |
| Consistency | Do the same components use the same padding, radius, shadow on every page? | Card/sidebar/pill values across routes |
| Density | Is there enough whitespace without excess scrolling? | Content width, section gaps, mobile folds |

## Round scoring

For each dimension: 1 (broken) to 5 (resolved). The round summary records the score and the highest-impact issue. A variant must improve at least one dimension without lowering another by more than one point.

## Round 1 focus

1. Grid / text alignment (reported by the owner).
2. Spacing scale consistency.
3. Sidebar rhythm.
4. Type hierarchy and reading measure.
5. Dark-mode contrast.
