# 0146: Explicit ownership reviews and inspector scope

Status: implemented, 2026-11-22. Bounded UI3.7 delivery.

## Field scope and source identity

Bridge property rows carry a display scope derived from the actual typed field:
drawing representation, electrical object, electrical occurrence parameter or
stable identity. Font/stroke/route geometry remain drawing fields; wire numbers
remain independent occurrence parameters even inside a pinned source. Existing
property access, applicability, inheritance origins and read-only restrictions
stay authoritative. Source-owned errors now identify the pinned root, name and
exact revision, rather than suggesting an unspecified Make local operation.

The inspector adds read-only source/ancestry rows for selected occurrence roots
and placed symbols. Symbols show the exact immutable artwork revision and real
device identity, independently of editable local appearance/position. Pinned
roots describe their structural lock and permitted occurrence parameters. Local
roots describe historical ancestry without claiming continued source matching.
Mixed applicability counts remain explicit.

Definition editors describe their independent draft scope and explicit revision
save/adoption boundary. Drawing defaults explains that inherited existing objects
can change, while creation presets only initialize new objects. No new preset
editor, implicit source mutation or publication behavior is introduced.

## Explicit ownership actions

The existing `DetachInstance` and `ForgetLocalOrigin` commands were headless
operations; the audit found they did not yet have registered UI actions. This
slice registers unbound `project.subsystems.make_local` and
`project.subsystems.forget_ancestry`, bringing inventory to 138. Edit, command
search, the selected subsystem inspector and its context menu share registry
availability and the normal dispatcher/input stream.

Only one explicitly selected occurrence root qualifies. Member, mixed and
multiple-root selections never infer an enclosing root or unlock additional
occurrences. Disabled reasons explain whether a pinned root or a local root with
historical ancestry is required. Tools, definition editors, unfinished fields and
protected input retain existing guards. A rejected part edit never makes its
occurrence local automatically.

Initial invocation opens a read-only review naming the root and exact source.
Cancel has initial focus. The bridge retains a single opaque review token with
the original action, core context and project session. Confirmation supplies only
that token and a fresh monotonic input ID. The dispatcher rechecks registry
availability and the original revision, then executes the existing command as
one project undo operation. It never reconstructs a target from a later selection.

Cancel/Escape revokes only the matching token. A late cancellation cannot clear a
newer review. Old, replayed, superseded, pending-field, changed-revision and replaced
project requests cannot commit. Frontend callbacks also check open-dialog state,
captured context/session and input guards. Opening, browsing and cancellation do
not edit the project. Project replacement clears retained ownership review state.

Make local preserves the complete historical binding and all equipment, terminal,
wiring, drawing and source identities. Forget ancestry is a separate operation
on already-local content; it removes the historical mapping without deleting the
bundled source. Exact command inverses restore provenance and pin state. Other
occurrences, immutable sources and external libraries remain untouched.

## Boundaries and revisits

No persistence schema, library publication, recommendation, adoption or local
merge contract changes. Publication remains outside project undo and consuming
pins remain explicit. Automatic owner selection, bulk ownership transitions,
local-variant merging and creation-preset editors require separate flows.

`SheetInspection` owns sheet inspector composition and pending-field canvas
selection interception; this fulfills the frontend root's pre-800-line review
trigger. The root is 789 lines. Ownership policy/commit has a cohesive application
module and its bridge review has a separate owner; the central dispatcher is
729 lines. Review again before new families push either root above 800 lines.

## Verification

Bridge regressions compare full authoritative projects through Make local,
forgetting, exact undo/redo and save/reopen, including other pins and immutable
sources. They cover current/superseded/cancelled tokens, late cancellation,
pending fields, changed/replaced documents, replay, root-only registry selection,
tools and inspector ancestry projection. Real Rust-backed browser workflows cover
review/cancel/confirm, source labels, exact saved bindings and undo, retained
equipment/wiring/drawings, pending fields and source-owned versus occurrence
parameter access. Aggregate gate outcomes and native/platform limits are recorded
in the implementation checklist.
