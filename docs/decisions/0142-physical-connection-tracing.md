# 0142: Read-only physical connection tracing

Status: implemented, 2026-11-22. Delivers UI4.1a; continuity UI4.1b remains pending.

## Physical graph and observation lifetime

`PhysicalTrace` walks actual terminal/conductor attachments through the existing
revision-bound `ConnectionReport`. Every attached end participates, including
branches and loops; isolated terminals and completely free spare conductors remain
valid seeds. A component is not an ordered path or a persistent net identity.
Device ownership, cable membership, bridges, fixed internal links, screen bonds
and coincident drawing geometry add no physical-wire edges. A/B endpoint identity
and free ends remain explicit in the report.

Only a single real terminal/conductor or its explicit anchor/route representation
can seed the registered `reports.trace` action. The registry owns availability;
menus, Review Inspect's compact dropdown, command search and captured object menus
share dispatch and monotonic input IDs. No default shortcut or extra ribbon track
is introduced. Device-wide or cable-wide tracing requires a later explicit contract.

The bridge returns a canonical physical seed, project session handle, captured
revision and all attached drawing destinations, including repeated sheet placements.
Unplaced objects remain inspectable without guessed drawing targets. These are
read DTOs; no project schema, undo entry, source ownership or connectivity changes.

## Navigation and freshness

The bounded shared report area lists physical members, endpoint/cable context,
real-object inspection and each explicit sheet appearance. Navigation retains the
original revision and project scope and reuses sheet selection/editor activation.
Trace navigation refuses unfinished fields, IME, gestures and active tools, both
before and after asynchronous reads. It never completes a property draft to make
a stale report usable. Sheet activation also retains the captured revision.

Document edits, equal-content undo and reopening invalidate the observation. Stale
rows are removed and an explicit Refresh trace uses the original canonical seed
at the current revision, never a newly selected object. A different project or a
missing original seed cannot silently substitute another trace. Detached callbacks
cannot cross report lifetimes, revisions, project sessions or protected input.
Definition editors require returning to a sheet before trace navigation/refresh.

## Ownership and revisit conditions

`WorkspaceOperations` now owns the shared operation lock, stale/replay snapshot
recovery and registry dispatch. This fulfills ADR 0141's required extraction before
another navigation family. The composition root stays at 797 lines and wires the
cohesive trace-panel owner; arrangement action membership resides with shared
action controls. Extract the remaining availability policy before another action
family or renewed growth above 800 lines; do not grow feature logic in the root.

The existing Rust action dispatcher is 847 lines after adding the small trace
outcome arm. Retain its central validated match for this slice: traversal and
projection already live in dedicated modules, and no topology logic was added to
the dispatcher. Before UI4.1b or growth above 870 lines, extract the cohesive
read-only report dispatch family while preserving the common registry/revision
validation path. This is a reviewed size exception, not a second dispatcher.

The current trace renders the complete component in the existing scroll bounds.
Large-component performance and virtualized presentation need measurement before
claiming scale. Full continuity must expose bridges/internal links/screen bonds as
separate typed relationships, never relabel them as physical conductors. Physical
native accessibility/pointer/IME acceptance remains separate from browser tests.

## Verification

Headless tests exercise branches, loops, free/isolated seeds, cable/bridge/internal
link exclusion, immutable reads and invalidation after undo/reopening. Bridge tests
exercise canonical anchor/route seeds, repeated sheet appearances, numbering,
wrong/missing/multiple targets and stale requests. Isolated frontend checks cover
original-seed refresh, detached callbacks, project/revision/editor/pending guards,
async inspection and operation-lock recovery. Real Rust-backed browser cases cover
sheet navigation, stale refresh after changing selection and unfinished properties.
The current gate outcomes are recorded in the implementation checklist.
