# 0141: Current-project design search

Status: implemented, 2026-11-22. Delivers the bounded UI3.4 search flow through the
existing registered `workspace.palette` entry and Ctrl/Cmd+Shift+P.

## Projection and scope

Add a read-only `design_search` snapshot projection for actual device occurrences,
conductors, cables and sheets. Physical objects appear once regardless of drawing
copies; unplaced devices, free/unnumbered conductors and empty cables are included.
Wire numbers remain exact strings, including leading zeroes. Device hierarchy,
conductor endpoint/cable labels and sheet document context help distinguish results.
Typed object targets and sheet targets remain separate. Search never treats names
or shortened IDs as authoritative identities. This is a bridge read DTO, not a
persistence format or a second document model.

The frontend captures the project handle, original context and rows when opening
search. Matching is deterministic normalized multiword text; IDs and wire numbers
are never parsed as JavaScript numbers. Results are grouped by type and include
context plus a collision-safe visible ID suffix within each typed group, with exact
IDs in tooltips and accessible names. For a nonempty query, groups follow their
best-ranked match: an exact wire number stays ahead of incidental device-ID
matches. Empty queries retain fixed type order. Render at most 100 matches and explicitly ask for refinement
when more exist. This bounds DOM work, not a measured large-project search claim.
Absent search projection data is reported as unavailable rather than an empty
project. R8 multi-project discovery remains outside this flow.

## Interaction and navigation

Commands remains the default mode on every opening; Design objects is a native
segmented choice inside the same palette. Registry actions, descriptions, locations,
availability and effective shortcuts remain the command-search authority. Search
text, mode selection, grouping and cancellation do not change project selection,
cameras or document history. Composition owns its keys; repeated Enter/Space do
not repeatedly invoke results, and native radio arrows remain native.

Physical results explicitly **Reveal in Electrical explorer**, using the existing
registered Find in explorer action and shared dispatch/operation queue. This opens
the explorer branch and focuses the exact row without changing selection or
camera. Existing row selection/context actions provide inspection and Locate on
drawing; search does not guess a representation for an unplaced or repeated source.
Sheet results use the canonical EditorWorkspace activation path and registered
editor action. Its optional search capture retains the original project/revision
through asynchronous preparation instead of rebasing to the current context.

Navigation rejects changed project/revision/view/selection/editor context, unknown
results, active gestures/tools and pending input. Definition editors can browse
project matches but explain that returning to a drawing sheet is required for
navigation. Host updates disable stale results while preserving query/identities.
Core validation, the shared monotonic input stream and existing lifecycle guards
remain authoritative. Render-generation guards prevent detached command/result
callbacks from acquiring a later search opening's context.

## Recent choices and ownership

An empty Commands search promotes up to eight **Recently chosen · this session**
IDs without duplicating result rows. Their current label/availability/shortcut
come from the registry, and each invocation captures the new opening's targets.
This records chosen commands, including tools later cancelled, rather than claiming
completed edits. It is transient palette presentation, not project undo, a durable
preference or retained command proposals. A disabled first match never falls
through to another command. Restart persistence remains a future workspace
preference contract if requested.

Search matching and navigation have cohesive owners. The composition root remains
806 lines after adding owner wiring and a palette guard refresh. This is a reviewed
exception: matching/capture/navigation logic is outside `main.ts`, while its shared
operation queue and dispatch wiring remain together for this delivery. Before the
next action/navigation family is wired, extract their cohesive orchestration owner;
also trigger that review before 850 lines. Do not add feature logic to the root.

## Verification and boundaries

Bridge tests cover physical counts despite drawing copies, duplicate/unplaced
objects, free conductors, exact numbering, sheet/document context, read-only files
and stale original-revision navigation after renumbering. Isolated frontend tests
cover normalized matching, ID collisions, captured scope, pending/stale/foreign
rejection, delayed sheet preparation, bounded session choices, unavailable/absent
data, IME/native mode keys and detached callbacks. Real Rust-backed browser cases
cover discovery/cancellation with stable camera/selection, exact explorer/sheet
navigation, recents and pending fields; existing command-discovery tests retain
captured mutator/undo and definition-editor behavior. See the
[verification record](../implementation-checklist.md#current-project-design-search-2026-11-22).

No new action ID, persistence schema, electrical connectivity, source adoption or
cross-project authority is introduced. Physical native accessibility/input,
other-platform runtime and measured larger-project search remain separate checks.
