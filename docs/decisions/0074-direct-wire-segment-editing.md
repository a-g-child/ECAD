# 0074: Direct wire segment editing

Date: 2026-11-11

Status: Accepted

Dragging an orthogonal route segment moves it perpendicular to its original direction. Pulling a straight anchored wire inserts two elbows; pulling an end leg sideways inserts a new connector stub. Connector endpoints, A/B anchor ordering, conductor identity, appearance and view remain unchanged. This is drawing geometry, with no inferred electrical connections or global rerouting.

Reuse the domain's existing `RouteEdit::MoveSegment` rule. The application prepares an immutable, whole-project-validated route proposal at its original session revision. The registered `drawing.route.edit_segment` action commits that closed proposal through the existing route replacement command, producing one exact undo step; no-op commits preserve redo. No persistence change is needed.

The bridge retains original geometry, selected segment and pointer grab offset. Every preview is computed against that original geometry rather than accumulated previews. Nearest-segment picking uses an inclusive explicit document-space tolerance, checked wide distances and original segment index as the deterministic tie-breaker. Invalid proposals invalidate earlier tokens. Lifecycle guards include retained edits, and cancellation leaves document/history untouched.

The sheet adapter reuses canvas pointer capture/cancellation and the shared latest-preview queue. Pointer release drains its own final preview before committing. Edit → Edit wire path provides segment choice and exact perpendicular coordinates through the same application path. Numeric input bypasses snapping. This slice does not introduce new snapping behavior for segment drags.

Vertex handles, route reconnection, global obstacle routing, and graphical polyline vertex editing remain separate work. Revisit the adapter boundary when another visual editor needs the same segment-edit gesture; keep geometry in the shared domain implementation.
