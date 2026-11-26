# 0139: Movement and layout tool guidance

Status: implemented, 2026-11-22. This delivers UI3.3c after the text/symbol and
path/shape slices. The full-canvas hosting contract remains [ADR 0130](0130-full-canvas-and-floating-tool-panels.md).

## Decision

Reuse the retained `CanvasToolPanel` presentation for sheet Move, Rotate, Mirror,
Align origins and Distribute origins. Keep the title and actual Apply/Cancel
buttons outside the scrolling body, with stable stage guidance, local errors and
non-live preview feedback. No new action, document field or tool owner is added.

Move presents its existing reference selector and exact absolute destination,
initially expanded in a native disclosure. It distinguishes initial positioning
from reviewing a chosen destination. Pointer snapping/cycling/suppression and
preserved drag grab offsets retain their existing behavior; identical pointer
status/error messages are not repeatedly announced. A failed preview keeps the
raw numeric fields and clears the ghost, with Apply unavailable until a valid
replacement is acknowledged.

Rotation and mirror retain an explicit exact pivot and their existing operation
choices. Alignment shows the selected origin axis and one exact coordinate;
distribution hides irrelevant coordinate controls and explains retained outermost
origins. An acknowledged unchanged layout explicitly offers Apply to close without
editing the document or disturbing redo. Local errors cover rejected replies as
well as transport validation failures. Hidden coordinate wrappers have an explicit
CSS rule so shared flex styling cannot expose inapplicable fields.

Exact coordinate input waits for composition end, and repeated Enter/Escape do
not repeatedly apply/cancel. Native disclosure keys keep their existing shared
input ownership. Edits do not enqueue new previews while commit is pending.

The existing movement/layout request pumps, generation guards, closed tokens,
original context and command/history semantics remain authoritative. Move drag
release still waits for the final pending preview; ordinary Apply/canvas finish
still requires an acknowledged current preview. Begin/commit failures retain their
existing lifecycle. This slice does not introduce new retry or retargeting policy.

## Verification and follow-up

Isolated tests exercise the real retained controllers/panel: exact values beyond
JavaScript's safe integer range, invalid-input recovery and token revocation,
composition/repeat protection, operation-specific fields, unchanged layouts,
invalid replies, cancelled-session errors, drag-release draining and deduplicated
pointer errors. Browser cases verify local errors, native disclosure keys, narrow
fixed footers, explicit pivots, hidden irrelevant fields, no-change guidance,
unchanged canvas bounds and cancellation against real Rust state. Existing movement,
rotation, reflection, alignment and distribution tests retain exact geometry,
snapping and undo/redo assertions. See the
[verification record](../implementation-checklist.md#movement-and-layout-tool-guidance-2026-11-22).

Wire/route guidance, repositioning/remembered panel placement, dragging and broader
failure recovery remain later contracts. Physical native pointer/IME/accessibility
and other-platform interaction acceptance remain separate. No persistence,
source ownership, electrical connectivity or registry inventory changes.
