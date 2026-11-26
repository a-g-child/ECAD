# 0092 — Interior route vertex handles

Date: 2026-11-18

Status: implemented; verification is recorded in the capability checklist.

## Geometry and ownership

A selected orthogonal conductor route exposes handles for its original interior vertices. Attached endpoints have no handles. Moving a waypoint changes drawing geometry only: conductor, A/B anchor identities, view and appearance remain exact. Coincident points and crossings never establish connectivity.

`RouteEdit::MoveWaypoint` is distinct from the existing strict `MoveVertex` operation. For an orthogonal route it retains the original previous/next vertices, adds deterministic local elbows in the original incoming/outgoing orientations and removes only adjacent duplicates introduced by the splice. Remaining explicit collinear points survive; there is no global simplification or obstacle routing. A destination equal to the original position retains the entire original path exactly. Endpoint indices reject, including free ends. The domain also supports direct interior moves on free paths, while this desktop tool remains orthogonal-only.

The application validates the complete candidate project and returns a closed route proposal at the original session revision. The existing registered Edit wire path action and exact route replacement command commit it as one undo operation. No-op commits preserve redo. No persistence schema changes are needed.

## Interaction and lifecycle

Interior handles use the shared canvas capture, drag threshold and cancellation path. Their original source indices are captured on pointer down. The retained tool computes every preview from the unchanged route and the original pointer grab offset, using checked wide arithmetic. Grid snapping applies to the resulting waypoint position; Alt suppresses it. Exact X/Y input bypasses snapping. Grid or geometry coincidence never chooses an electrical target.

Edit → Edit wire path now offers original segments and interior vertices in the same chooser. Switching invalidates earlier proposals and restores geometry from the captured original route. The shared latest-preview queue drains the release position before committing; invalid input invalidates prior tokens. Existing tool lifecycle guards protect close, file operations and editor changes. Escape, pointer loss and cancellation leave history and saved state unchanged.

Scene DTOs expose route mode for handle eligibility, with display-only floating coordinates. Exact requested positions and identities remain strings. Handles keep a constant screen radius and appear only for a single selected orthogonal route. Their overlay is separate from persisted geometry and selection bounds.

## Remaining R3 work

Waypoint insertion/removal UI, topology reconnection/disconnection review across every affected view, cable/core assignment and richer physical/electrical semantics remain separate slices. Revisit the shared tool naming/transport if another editor needs these sub-element gestures; the existing segment protocol now carries explicit vertex selection without changing existing clients' default segment behavior.
