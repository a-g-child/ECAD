# 0145: Visited hierarchy trails and named camera views

Status: implemented, 2026-11-22. Bounded UI3.6 navigation delivery.

## Visited sheets

The existing bounded hierarchy return history now projects actual source and
destination sheet identities/labels in bridge snapshots. Missing sheets remain
explicitly missing. A compact breadcrumb trail beside the bottom editor pills
shows only the contiguous suffix ending at the current sheet. It never infers
subsystem parentage or chooses the first sheet containing an object. Legitimate
cycles retain distinct visit positions. Project replacement clears the trail.

Back and earlier breadcrumbs invoke the existing registered `hierarchy.back`
action through the shared monotonic input stream. Multiple steps verify the
captured project session, document revision and expected sheet before every
return. Pending fields, gestures, tools, composition and modal operations block
navigation; no field is silently completed. The normal activation effect reopens
the exact deliberately closed destination tab, retaining ordinary per-sheet
selection/camera behavior. Navigation stays outside document undo.

Following a hierarchy link previously constructed its action reply snapshot
before recording the return edge. The reply now includes the updated trail
immediately; a regression checks the reply itself against a fresh snapshot.

## Personal named cameras

The unbound registered `workspace.camera_views` action opens one shared dialog
from View, command search and the bottom strip. It supports explicit save,
restore, rename and delete for the current editor. The document, template and
symbol dispatchers expose the same read-only request, with ordinary tool/context
availability. Inventory becomes 136 actions. No project/library schema changes.

`EditorCameras` obtains and restores cameras through their concrete sheet,
template-preview and symbol owners. Template restoration updates its internal
camera/grid state as well as the rendered view. Display-only camera coordinates
remain floats; exact domain coordinates and electrical geometry are untouched.

Versioned local preferences use `ecad.camera-views.v1`. Scope combines stable
project identity, chosen file path and exact sheet, template definition/variant or
symbol definition identity. A different file copy or Save as destination starts
a separate scope. Untitled projects use their project session and do not imply
durable recovery. Reopening a saved file resolves its original scope without
depending on temporary editor-session epochs.

Compatibility records paper dimensions and sheet view mapping/origins/scale,
template paper, or the symbol-local millimetre coordinate contract. Incompatible
entries remain visible as layout changed and cannot restore. Returning the
original layout, including through undo, restores eligibility. Geometry edits
inside a compatible coordinate frame do not invalidate a useful camera.

Every callback rechecks the captured session, document/editor revision, scope,
compatibility, pending fields and IME state. Stale or detached callbacks neither
write preferences nor restore another editor. Opening/browsing/cancelling and
all camera operations preserve authoritative data, dirty state and undo history.

## Preference limits and revisits

Reads and writes validate the whole versioned payload: finite bounded camera
boxes, unique names per scope, at most 24 views per editor, 200 in total and a
256 KiB serialized limit. Unsupported/malformed data is retained until explicit
reset. Storage failures report errors and preserve existing data. Each mutation
rereads and merges other scopes; storage events refresh an open dialog while
retaining its name draft. This is ordinary browser preference storage, not an
atomic cross-window compare-and-swap protocol.

UI5/R8 should revisit migration when a file moves, Save as inheritance, removal
of obsolete file scopes, shared workspace profiles and native preference storage.
Do not infer global absence from a missing local entry, or put camera state into
electrical models to solve workspace persistence. Hierarchy history remains
session-only; named views do not imply complete workspace restoration.

## Maintainability and verification

Movement/group-layout dispatch is extracted into `layout_dispatch`, preserving
common input/registry/revision validation in the central dispatcher (723 lines).
Editor context construction is extracted from the frontend composition root
(798 lines). Review before another feature pushes that root above 800 lines.

Isolated tests cover visit cycles/missing links, preference limits/recovery,
file and definition identities, coordinate compatibility, actual camera-owner
delegation and stale/pending/foreign/closed dialog callbacks. Rust tests cover
read-only action outcomes and current return-trail projections. Real browser
tests cover closed-tab breadcrumb return, saved view CRUD/reload, pending fields,
unsupported preference reset and template/symbol camera restoration. Gate results
and physical native/platform limits are recorded in the implementation checklist.
