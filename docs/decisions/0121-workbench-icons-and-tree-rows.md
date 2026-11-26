# 0121 — Workbench glyphs and aligned tree rows

Date: 2026-11-20

Status: accepted, bounded first rollout

## Decision

Extend the existing checked SVG inventory with distinct line, rectangle, ellipse,
picture, sheet, document, folder, terminal, port and anchor glyphs. Drawing,
Template and Symbol ribbon definitions use the actual primitive's glyph; paths
and electrical wires remain visually distinct. Keep captions and existing action
identities rather than relying on icons or colour alone.

Keep the ribbon's existing two-row command layout, 96 px shell and reserved group
widths. Use 20 px command icons and 11 px captions with reduced internal spacing.
This makes the first visual improvement reviewable without moving the canvas,
changing saved pins or breaking aligned Drawing/Template groups. Larger vertical
commands remain a separate measured layout proposal.

Electrical/page trees replace letter badges with semantic SVGs. Known types share
one presentation mapping; an unknown bridge kind uses an explicit generic object
glyph. Glyphs are decorative, leaving literal labels as accessible names. Leaf
and branch icons align at each depth using a shared 16 px indentation token.
Page summaries and object rows both use the existing Compact/Comfortable 28/32 px
height token. Selected glyphs inherit the theme's selection text colour. Preserve
native disclosure keyboard behavior, focus, multi-selection, captured identities,
sheet guards, full label titles and long-label ellipsis.

## Scope and revisit conditions

This changes presentation only. No new registered actions, model/bridge schemas,
preference migrations, geometry commands or document history are introduced.
Definition-editor and catalogue trees shipped in the separate follow-up
[ADR 0122](0122-definition-and-catalogue-tree-presentation.md). Revisit the
horizontal ribbon when adopting larger vertical primary commands, and measure
actual caption fit and canvas bounds before changing its outer geometry.

## Verification

Real Rust-backed browser checks cover narrow caption fit, distinct drawing glyphs,
hierarchy alignment, both theme/density combinations, keyboard selection and
disclosure, stable canvas bounds and the existing pin/editor/page guard workflows.
Host compilation/tests do not establish native interaction or other-platform
acceptance; current gate results are recorded in the implementation checklist.
