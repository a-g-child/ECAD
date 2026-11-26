# 0140: Wire and route tool guidance

Status: implemented, 2026-11-22. This delivers UI3.3d after
[movement/layout guidance](0139-movement-and-layout-tool-guidance.md), using the
existing [full-canvas host](0130-full-canvas-and-floating-tool-panels.md).

## Decision

Wire and conductor-first routing share the retained tool panel body, local error
surface and fixed Flip bend/Back/Finish/Cancel footer. Stages distinguish choosing
an existing conductor, a real source pin, a destination/bends, an explicit existing
connection choice, and review/finish. Accepted bend counts are separate from hover
intent. Finish explains why it is unavailable. Missing connection choice is a
normal stage, not an error or permission to create a parallel conductor implicitly.

Keep the connection distinctions from [ADR 0087](0087-project-diagnostics-and-conductor-first-routing.md).
Wire may create a conductor or explicitly reuse one; W selects a real existing
conductor first and cannot change connectivity. Choosing an already-routed conductor
retains its no-edit selection behavior. Clicking an unambiguous valid destination
still finishes automatically. This slice adds no confirmation step or repeat mode.
Ordered captured clicks, latest-preview draining, pin eligibility and original
closed proposals remain owned by the existing tool/application pipeline.

Extract wire stage/choice presentation into `WireToolPanel`, keeping wire intent,
async requests and electrical decisions in `WireTool`. Deduplicate repeated preview
status messages. Preview/choice/finish errors are local, and a failed Finish cannot
reuse the preceding token without a fresh acknowledged preview. Ignore late begin,
queued error and commit callbacks after replacement. Finish checks its generation
after draining; key/Alt updates cannot enqueue previews while committing.

Segment/interior-vertex editing uses the same body/footer/error presentation.
An initially expanded Exact geometry disclosure labels the actual perpendicular
segment axis, or explicit vertex X/Y, with inapplicable fields hidden. Selection
and geometry remain the original route's indices/identity; pins stay fixed. Numeric
composition waits for completion, and repeated Enter/Escape do not apply/cancel
repeatedly. Pointer release continues to drain its own final preview before commit.

Part selection captures its requested index before awaiting pending previews, shows
checking state and locks Apply/fields until the choice is acknowledged. Failure
clears the ghost and retains a local error; a preceding valid token cannot apply.
A valid route preview clears the old status-bar error too, with deduplicated
messages so pointer updates do not repeatedly announce unchanged guidance.
Replaced initialization cannot return a drag handle for the new tool, and stale
commit callbacks cannot clear it. These are frontend lifetime guards, not a new
editing/retry protocol. Broader begin/commit failure recovery remains separate.

## Verification and remaining scope

Six isolated checks exercise real retained controllers/panels/queues with bounded
transport fixtures: accepted source/bends/Back, explicit ambiguity, conductor-first
selection, local errors, cancelled/replaced work, exact large coordinates,
composition/repeats, part-choice locking and final drag draining. Two real-state
browser cases cover narrow panel stages/errors/disclosures/fixed actions and
unchanged document state on cancellation. Existing wire/route cases preserve pin
snapping, captured rapid clicks, conductor A/B identity, existing-route selection,
route/vertex geometry and exact undo/redo. Pointer fixtures pan complete gestures
into exposed canvas and also reserve visible report surfaces. See the
[verification record](../implementation-checklist.md#wire-and-route-tool-guidance-2026-11-22).

No persistence, electrical topology, authoritative coordinates, source ownership,
registry inventory or command/undo contract changes. Repositioning/remembered panel
placement, dragging, repeated placement and physical native/other-platform
interaction acceptance retain their existing follow-up scope.
