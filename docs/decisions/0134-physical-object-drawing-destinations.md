# 0134 — Explicit drawing destinations for physical objects

Date: 2026-11-21

Status: accepted

## Decision

Extend the existing Locate on drawing action rather than adding an alternate
navigation dispatcher. A headless application query returns typed representation,
view and attached-sheet identities for real project sources. Device destinations
include their symbols and terminal anchors; terminal destinations are their
anchors; conductor destinations are their routes; cable destinations are routes
of their actual member conductors. Never follow geometry, names, connected wires,
reusable source bodies or subsystem membership to infer an appearance.

Keep repeated sheet placements distinct and use document sheet order followed
by stable representation order. Unattached views and objects without appearances
are unavailable; this is not a claim that the physical object does not exist.
Existing exact drawing navigation retains its captured matching-sheet/unique-sheet
fast path. Physical sources always offer an explicit choice, even for one result.
An exact representation with several sheets and no matching captured sheet now
also offers a choice instead of failing for ambiguity.

The additive bridge reply carries the original source context and a closed list
of labelled sheet/view/representation destinations. The host opens a compact
keyboard-navigable dialog only after the normal operation queue releases. IDs
remain in accessible labels and tooltips. Current-view candidates can preview
through the existing transient highlight owner; other views do not pan or open
on hover. Escape/Cancel keeps selection, camera, document and history and restores
the source explorer row when appropriate.

Choosing sends a distinct strict bridge envelope with the original source,
revision, exact target/sheet and a new ID from the shared monotonic input stream.
It invokes the same registered action with typed destination parameters. The core
checks source membership, exact view and attached sheet again at that revision.
Foreign, stale or replayed choices fail. Pending inspector fields, retained reviews,
active tools and definition editors remain protected. Successful replies reuse
existing guarded sheet activation and selection/reveal; there is no busy-lock
bypass or new document command. Selection/source changes while the dialog is
open invalidate it, rather than replacing its captured source.

Object navigation queue/dialog ownership moves out of the composition root into
a cohesive frontend controller. The central application dispatcher remains over
800 lines (832 in this slice) because it is still the single exhaustive handler/
parameter boundary with shared replay, availability and source checks; navigation
calculations now live in their own module. Retain this bounded exception and
extract a cohesive review/parameter family before the next substantive handler
expands this file. Do not create a second authority to reduce the line count.

## Verification and remaining scope

Headless tests cover ownership across views, repeated placements, unattached
views, unplaced sources, cable membership and forged target/view/sheet parameters.
Bridge cases cover source context, exact choice, read-only history, stale/replayed
inputs, active previews and retained inspector fields; symbol-library integration
covers placed symbol discovery. Isolated UI cases cover queue release, deep
capture, local/remote previews, cancel/focus, explicit choice, changed sources,
composition/repeats and blur. The real-state browser workflow now exercises
physical-source choice and cancellation; sandbox limits may prevent its execution.

Registry inventory stays 133; persistence does not change. Keyboard-only overlap
location fallback, additive overlap picking, mixed context actions, broader object
search and electrical tracing remain separate task slices. Ports/subsystems have
no inferred destination through their descendants in this slice.
