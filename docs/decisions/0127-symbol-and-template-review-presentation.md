# 0127 — Symbol and template review presentation

Date: 2026-11-20

Status: accepted

The shared compact frame now covers symbol placement, Save as new symbol, symbol
revision adoption and template revision adoption. Retain existing controls,
listeners, identifiers, captured revisions, preview tokens and failure recovery.
This changes presentation only; publication remains separate from project undo
and consuming drawings stay pinned until explicit adoption.

Placement retains its native form and Enter-to-pointer submission. Numeric
placement stays an explicit secondary action. The pin-to-terminal list scrolls
inside the bounded body; validation and actions stay visible. Saving a separate
symbol keeps its raw name/destination and the source draft on failure/cancel.
Name and destination have visible labels; validation uses an alert region.

Revision reviews use the shared wider frame and retain complete current/target
artwork, mapping tables, source restrictions, affected-route previews, sheet and
document selections, and field mappings. Evidence scrolls while action and
validation bands remain visible. Comparisons stack in narrow windows; wide pin
tables scroll within their evidence area. A former template content wrapper is
removed rather than wrapping the whole dialog in preview-specific styling.
Symbol preview captions use paper ink on their white preview surface in both
themes; application theme never changes saved drawing colours.

Browser checks exercise fixed headers/footers, bounded geometry and visible
validation alongside real copy-save, native Enter, cancel, exact adoption/undo,
connected-route preservation and offline reopen workflows. They include both
densities/themes and 480 px layouts. Current gate results are recorded in the
implementation checklist. Detached catalogue browser layout and remaining
creation/artwork dialogs are separate follow-up work.
