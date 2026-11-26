# 0122 — Definition and catalogue tree presentation

Date: 2026-11-20

Status: accepted

## Decision

Extend the compact workbench tree presentation to template structure, symbol
artwork/pins and the symbol catalogue. Shared definition buttons provide a
decorative semantic SVG, literal label, complete hover title and native button
keyboard behavior. Add distinct table/cell and local-pin glyphs; a local pin uses
a connection-point glyph, separate from ribbon customization's pushpin.

Template rows project the controller's existing paper, cell-group, whole-table or
artwork selection. Symbol rows project identified artwork and pin selection,
including multiple selection, with body selection when the selection is empty.
Selection styling and `aria-pressed` do not introduce another selection owner or
edit command. Keep symbol navigator rendering in its own cohesive module and
restore focus by stable object identity only when focus originated in that
navigator. Canvas and inspector focus remain owned by their existing flows.

Catalogue sources/categories, definitions and exact revisions have distinct
glyphs and retain existing tree keyboard navigation and identity keys. Label
catalogue summaries explicitly so decorative disclosure characters do not become
part of their accessible names. Keep revision/recommendation text and full titles.

All rows use the shared Compact/Comfortable 28/32 px heights. Long definition names
use ellipsis with full literal names available through titles and accessible
labels. Catalogue rows have a 160 px minimum, and exact revision rows reserve
220 px to keep their short revision/recommendation text readable. Deep categories
may scroll horizontally inside the existing sidebar; they do not widen the
dialog or main workspace. Indentation uses the existing 16 px token.

## Boundaries and revisit conditions

Publication, source ownership, immutable revision selection, draft completion,
undo/redo, retained sessions and renderer geometry retain their existing owners.
This introduces no new registered action, schema or preference migration. The
shared header/menu rollout shipped separately in
[ADR 0123](0123-shared-headers-and-bounded-menus.md); navigable preferences remain
a follow-up.

Revisit row minimums and horizontal navigation with a measured broader catalogue
layout change. Long names and deep paths must not silently displace the results,
preview or editor canvas. Catalogue virtualization and alternate hierarchy models
are independent scope, not part of this styling change.

## Verification

Real Rust-backed browser checks exercise long literal cell/pin names, selection
projection, multiple selection, keyboard focus, theme/density updates, exact undo,
category publication and revision selection. The existing 320-definition,
640-revision fixture also checks ten nested categories, long names and visible
recommendation text. Current aggregate results and platform limits are recorded
in the implementation checklist.
