# 0148: Connected wire section removal and simplification

Date: 2026-11-23

Status: implemented; verification recorded in the implementation checklist. ADR 0149 supersedes the initial Remove segment label and Delete/Backspace behavior with an explicit Collapse section button; true electrical cutting remains separate.

Actual direct segment and interior waypoint edits simplify duplicates and redundant between-points on horizontal/vertical legs of the edited route. Exact no-ops retain original points and redo; reversals survive. This supersedes ADRs 0074/0092's collinear-waypoint preservation after direct edits. Anchor movement, group transforms and other views retain their existing policies. Current routes have no waypoint-owned label/branch/pin metadata: revisit simplification before introducing such ownership.

`RouteEdit::RemoveSegment` retains initial/final coordinates, conductor, view, A/B anchors and appearance. It replaces the section and its adjacent bends between their outer neighbors. Free paths reconnect directly. Orthogonal paths try both elbow orientations, prefer fewer vertices and use incoming orientation to break ties. Reject when no shorter valid connected path remains. Geometry never disconnects or deletes electrical objects; obstacle avoidance remains separate.

The existing orthogonal Edit wire path chooser selects an original section. A dashed overlay marks it during whole-path preview. Remove segment and canvas Delete/Backspace prepare a closed proposal in the retained bridge session. Apply/Enter dispatch the registered Edit wire path action and exact replacement command; Escape cancels. Native fields, IME, repeats, original revision, token invalidation and preview ordering retain their protections. Removal is a parameter of the existing action, not another global shortcut.

Diagonal direct dragging and richer click-to-select subelements remain a follow-up: arbitrary diagonal movement needs an explicit exact-coordinate constraint policy. Revisit transport and picking together when that policy is implemented.
