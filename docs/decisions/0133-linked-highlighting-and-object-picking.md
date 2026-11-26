# 0133 — Linked highlighting and captured object picking

Date: 2026-11-21

Status: accepted

Follow-up: [ADR 0135](0135-keyboard-overlap-starting-points.md) adds selected-object
keyboard starting points and expires stale pointer locations.

## Decision

Project snapshots expose additive, read-only representation/source links built
from actual symbol/device, anchor/terminal/owner and route/conductor/cable
relationships. These are presentation DTOs outside persistence. No proximity,
net inference or renderer geometry contributes to the relationships.

Hover highlights the object and its direct links in the current drawing view.
A source highlights its visible representations; a representation highlights
its sources. Expansion is deliberately non-transitive, avoiding sibling and
cross-view highlights. It changes no selection, tree expansion, camera, authored
ink or history. Busy work, tools, unfinished properties, modal surfaces and
IME suppress hover. Leaving, camera changes, blur and changed project/view/sheet
clear it. Picker previews use a separate transient channel.

Register Select other centrally, unbound, in View, command search and canvas
object menus. The core validates captured revision/view, active tools and input
delivery; the renderer captures the closed candidate list from actual SVG hits
before requesting the interaction. Deduplicate glyph hits by typed identity,
preserve stacking order and exclude other views and foreground UI panels.
A context menu freezes its original hit list before becoming a modal overlay.
The popup opens only after the action releases the existing operation queue.

The compact keyboard-navigable popup shows names and kinds, with exact IDs in
accessible names/tooltips. Focusing or hovering a candidate previews it. Only
activation selects it through the existing selection owner. Escape/Cancel keeps
the current selection and restores canvas focus. Opening an existing object
context menu retains its existing preselection behavior. The picker itself
never creates connections, document commands or an undo entry. Pending property
input is protected rather than implicitly applied when opening this surface.

Reject stale lists after revision, view, sheet, camera or viewport changes;
do not re-query candidates after the asynchronous core reply. This first slice
uses the last canvas pointer location, including keyboard invocation after
pointing. It does not introduce a click-cycle gesture, definition-editor picking,
additive picking or a physical-object destination chooser.

## Verification and revisit conditions

Bridge tests cover real ownership projections, symbol links, read-only picking,
missing views, stale contexts and active tools. Isolated frontend tests exercise
hit deduplication/order, view filtering, non-transitive links, hover lifecycle,
preview/cancel, exact choice, foreground panels and delayed/changed contexts.
A real-state browser scenario creates overlapping annotations and checks the
registry-to-popup handoff and cancellation. Browser execution remains subject to
the documented sandbox restriction; do not infer an interaction pass from the
isolated tests. Revisit pointer location fallback for keyboard-only picking,
physical representation choices and large-scene profiling with their task slices.
