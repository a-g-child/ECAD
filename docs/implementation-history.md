# Implementation history

Archived on 2026-11-12 from the incremental implementation checklist. These entries record individual delivery slices; old test counts, “next” steps and unchecked items describe their date, not current status. Do not append new work here. Use the [current capability checklist](implementation-checklist.md) and [roadmap](roadmap.md).


Current UI rework follows the [contextual editor integration roadmap](contextual-editor-integration.md); earlier entries below record delivered historical slices, not competing future UI plans.

The [original-scope integration review](product-scope.md#scope-and-integration-review--2026-11-10) distinguishes working desktop behavior, headless foundations and remaining design, and audits the original end-to-end milestone. Use it when prioritising gaps rather than counting historical unchecked entries as wholly missing features.

The [first electrical authoring plan](electrical-authoring-plan.md) and [decision 0069](decisions/0069-first-electrical-authoring-workflow.md) define six implementation slices. New project and the headless symbol/mapping/command/persistence foundation are implemented; visible device/symbol placement and connection/export work remain pending. No design checkbox implies a new runtime capability.

Status: headless lifecycle plus project-local hierarchy, interfaces, and cable grouping implemented. Immutable reusable definitions, independent instances, and make-local ancestry are implemented. Explicit pinned-instance adoption and local shared-library publication/recommendations are implemented; explicit registered-file known-use discovery is implemented; durable registries and local-variant merging remain planned. Checked items describe executable behavior or completed checks, not the full intended CAD product.

## 1. Working foundation

- [x] Cargo workspace with separate domain, application, and adapter crates.
- [x] Portable `cargo xtask` runner with offline/locked quick, full, and scale profiles.
- [x] Enforce domain/application dependency boundaries through Cargo metadata.
- [x] Formatting, Clippy, required public rustdoc, doctests, and warning-free documentation checks.
- [x] Typed, caller-supplied device, terminal, and conductor identities; deterministic ordering.
- [x] Generic devices with terminals and individual conductors with optional end attachments.
- [x] Reject duplicate identities, blank required labels, dangling attachments, and deletion of connected devices without partial mutation.
- [x] Revision-guarded commands with localized inverses, undo/redo, redo branching, and configurable history count limits.
- [x] Keep failed edits and no-ops from corrupting history or advancing revisions.
- [x] Separate disk DTOs from domain types; experimental versioned, deterministic JSON with final LF.
- [x] Set repository LF attributes for source and golden JSON fixtures across checkout platforms.
- [x] Reject unsupported versions, unknown fields, invalid references, and malformed documents.
- [x] Save through same-directory staged replacement; save/reopen and failed-replacement integration tests.
- [x] Golden fixture and real temporary Git workflow verify unchanged saves, focused diffs, and branch content restoration.
- [x] Runnable two-device/one-conductor headless example.
- [x] First bounded headless scale probe with correctness checks and JSON results.

## 2. Complete the document lifecycle

- [ ] Select and pin an exact Rust toolchain using a supported rustup channel/version; keep dependency setup reproducible on all target OSes.
- [x] Define fallible OS-random UUID-v4 generation and persistent project lineage identity, distinct from process-local session epochs and file paths.
- [x] Add process-local session epochs so equal revision sequences in separate/reopened sessions cannot accept each other's commands.
- [x] Track saved checkpoints/dirty state through successful/failed saves, undo/redo, divergent branches, no-ops, and history eviction.
- [x] Introduce ordered compound transactions for multi-object edits with rollback on failure and one undo operation.
- [x] Integrate saved-state handling with external changes through a versioned document controller, guarded saves/save-as, and validated explicit reload policies.
- [ ] Define memory/byte budgets for history and test long editing sessions.
- [x] Add content-based external-change detection and explicit document-reload/history invalidation, including a real Git checkout regression.
- [ ] Define cooperative locking/concurrent-writer guarantees and path-alias handling beyond the current optimistic check/replace window.
- [ ] Specify and test recovery/durability, metadata preservation, and multi-file save behavior before adopting a multi-file project format.
- [ ] Set input/resource limits and add malformed-input/failure-injection cases as the format grows.
- [x] Define explicit v1 migration assigning a chosen project ID; retain v1/v2 fixtures and test lossless v2-to-v3 upgrade with electrical identities preserved.

## 3. Hierarchy and cable vertical slice

- [x] Model definition lineage, immutable revision, and placed occurrence as distinct identities.
- [x] Introduce project-local occurrences with dedicated `SubsystemId`, nested containment, cycle rejection, stable iterative paths, and a provisional depth guard.
- [x] Add explicit external interfaces and conductor continuity across every exited subsystem boundary without duplicate terminal objects.
- [x] Add cable assemblies with unique core membership and consistency between overview endpoints and detailed terminations.
- [x] Build the controller/conveyor example with a junction, nested sensor assembly, one cable, and internal wiring.
- [x] Test boundary mappings, reorganization rejection, atomic rollback, save/reopen, undo/redo, canonical loading, and schema compatibility.
- [x] Instantiate immutable project-bundled revisions with complete independent ID mappings, locked internals, and root-interface wiring.
- [x] Make an occurrence local while retaining ancestry; restore pinning and metadata through undo/redo.
- [x] Persist reuse in v4, preserving v2/v3 electrical identities; reject malformed mappings, aliases, and conflicting revision bodies.
- [x] Compare immutable revisions and explicitly adopt selected pinned occurrences with compatible identity preservation, atomic undo, and rejection of invalid external references.
- [x] Test independent two-project adoption, offline reopening, stale plans, structural changes, and exact rollback.
- [ ] Build interactive conflict resolution and a deliberate local-variant merge/migration workflow.

## 4. Foundational editing contracts

- [x] Implement typed metadata and union inspection for all existing electrical object fields, with applicability, mixed/uniform values, semantic ownership, typed reference kinds, and access restrictions.
- [x] Implement portable drawing creation presets, named/project/view per-property inheritance, explicit override intent, and reset for fonts, text height, stroke width, and colour.
- [x] Bulk-edit supported electrical fields across mixed selections atomically; report changes, no-ops, and inapplicable pairs; reject actual restrictions/validation failures without partial mutation.
- [x] Extend union inspection/bulk editing to annotations and graphical polylines, with typed document lengths, effective origins, and exact inheritance-aware undo.
- [ ] Extend properties to physical wire attributes, library assignments, and custom schemas with their real fields.
- [x] Establish a headless action registry with shared availability, typed invocation requirements, explicit default/unbound policies, and searchable disabled actions.
- [x] Compile portable user keymaps with unknown-reference/scope/duplicate/prefix diagnostics; route direct keys, chords, function keys, and sequences with protected input, repeat policy, captured targets, timeout/cancellation, and replay protection.
- [x] Dispatch supported actions through the real document/history/save/property/creation contracts, preserving original typed failures.
- [ ] Build native/web event normalization and menu wiring, keymap editor/preference-file lifecycle, physical/layout/reserved-key policy, action-ID migrations, and actual palette/placement controls.
- [x] Add integer-micrometre drawing views, positioned annotations, and retained whole graphical polylines separate from electrical identity.
- [x] Add view-local real-terminal anchors and whole conductor routes with exact electrical continuity and independent geometry across views.
- [x] Implement headless whole-route replacement, indexed vertex/segment edits, and deterministic first-leg/bend anchor adjustment with exact localized undo.
- [x] Add preflighted numeric group translation, explicit-coordinate origin alignment, and fixed-extrema origin distribution for annotations, graphical paths, and terminal anchors.
- [x] Move anchor groups simultaneously, translate complete routes when both ends share an offset, and retain exact union-layout inverses for one-operation undo.
- [x] Register M movement and remappable alignment/distribution actions; test selection validation, overflow, distribution ties, rollback/checkpoints, stale replies, and strict save/reopen.
- [x] Query deterministic terminal/endpoint/midpoint/grid snap candidates, with explicit radius, exclusions, stable ties, integer rounding, suppression, and cycling.
- [x] Prepare exact transient layout/move geometry at a captured revision and commit matching proposals through M and normal document/session history; reject stale/different-session previews, including no-ops.
- [x] Add exact pivot-based quarter-turn/mirror group transforms, complete internal-route transforms, local external-route adjustment, fixed-origin/self-loop edit reporting, exact previews, and R/remappable mirror actions.
- [x] Test transform overflow/rollback, four-turn and mirror cycles, upright annotation policy, independent views, closed-preview action guards, and v6 save/reopen/checkpoints.
- [ ] Add visual-bounds/edge-gap layout, symbol/live-label attachment, arbitrary-angle/scale and text-orientation transforms, interactive tools, spatial indexing/hysteresis/alignment snapping, pinned waypoints, and broader geometry operations.
- [x] Test electrical property applicability/types, pinned ownership, label uniqueness, topology validation, compound rollback, stale plans, saved checkpoints, and exact undo/redo.
- [x] Test style/default precedence, captured creation intent, equal overrides, reset/undo, focused shared-style persistence, strict drawing schema, malformed geometry/roles/references, and v2–v4 upgrades to v5.
- [x] Test shortcut conflicts/typing/composition/repeat/replay protection, context capture, sequence behavior, unknown imports, and shared real-document invocation.
- [x] Test route attachment/deletion guards, revision-adoption conflicts, no accumulated elbows, shared-anchor and self-loop movement, mixed properties, rollback/checkpoints, W requests, separate creation presets, and strict v6 persistence with v5 compatibility.
- [ ] Test native keyboard/menu focus behavior and interactive geometry invariants with their implementation.

## 5. Desktop interaction prototype

- [x] Build a bounded Tauri/TypeScript/SVG prototype and verify native macOS build/launch.
- [ ] Validate the frontend/rendering choice natively on Linux and Windows before treating it as a release decision.
- [x] Add bridge-v1 DTOs and full revisioned projections, stale-request/context validation, lossless identity/revision/editor strings, and host input-ID resynchronization.
- [ ] Add incremental projections, cancellation/background budgets, generated comprehensive transport schemas, and large-document scene virtualization.
- [x] Build fixed shell-owned pane bounds, shared menu/tool/property/table controls, reserved status feedback, and internal scrolling; test long values, errors, and resizing.
- [x] Implement SVG pan/zoom, fit, whole-object/mixed selection, right-click/full Properties, bounded typed bulk editors, shared undo/redo/save/open/fit/palette/report paths, and protected keyboard input.
- [x] Integrate M with host-retained closed previews, explicit reference choice, exact numeric placement, terminal/endpoint/midpoint/grid feedback, cycling/suppression, and one-step connected-route movement.
- [x] Verify preview/commit agreement, cancellation, invalid proposals, saved geometry/history, and frontend-clock reload protection through local bridge/browser tests.
- [x] Establish CAD wheel controls, directional/additive marquee selection with stroke/text bounds, direct group dragging with preserved grab offset, and asynchronous release/cancellation regressions.
- [x] Integrate R rotation and mirror controls with exact pivot fields, shared preview geometry, invalid/stale/cancelled proposal guards, one-step history, and saved-file/browser regressions.
- [x] Integrate T annotation placement with generated UUIDs, real text presets, literal previews, snapping/exact input, one-step creation/save/history, deleted-selection cleanup and control-focus regressions.
- [x] Make text multiline-capable without object conversion: shared textarea controls, explicit line/blank-space rendering, complete selection/Fit bounds, multiline captions/reports, and creation/property/history regressions.
- [x] Integrate P retained graphical paths with accepted/tentative geometry, exact/snapped vertices, draft Backspace/cancel, queued click intents, one-step creation/history and stroke-preset/save/whole-object regressions.
- [x] Group commands into fixed File/Drawing/Library ribbons with quick access, accessible tab navigation, draft/viewport preservation, shared action dispatch and explicit planned library/Git controls.
- [x] Integrate origin Align/Distribute through shared ribbon/menu/palette eligibility, editable exact previews, connected-route movement, no-op redo preservation, and real save/history/minimum-width regressions.
- [x] Expose project font/text-height/stroke-width/colour defaults through shared actions, a bounded modal editor, atomic validation, inheritance-preserving updates, exact save/history and no-op redo checks.
- [ ] Add interactive wire/symbol placement, sub-element hit testing/selection, docking/splitters, and broader native interaction.
- [x] Verify browser edit-to-core-to-render agreement, failed-edit focus retention, one-step undo, real saves/conflicts, report values, and fixed pane bounds using Chromium with the real Rust bridge.
- [ ] Verify interactive tool preview/commit agreement and cancellation in the native UI.
- [ ] Add native UI automation appropriate to each platform and representative rendering tests.
- [ ] Demonstrate coordinated overview and detailed wiring views backed by the same objects.

## 6. Libraries, labels, and project Git integration

- [ ] Add generic device/symbol, cable/wire, and manufacturer-part definitions with explicit terminal mapping.
- [ ] Add project-owned/pinned library content and explicit update adoption.
- [ ] Evaluate importing existing Pinout Generator documents; implement live connection-label bindings.
- [x] Retain project-local variant ancestry and verify two-project pinned adoption independently.
- [x] Publish immutable revisions to a local shared library with explicit recommendations, strict canonical schema, and guarded coherent persistence.
- [x] Coordinate cooperating library writers, reject history rewrites/stale versions, and test independent two-project import/adoption plus offline reopening.
- [x] Discover registered project references read-only, separating exact pins, local ancestry, and bundled-only revisions with explicit coverage/freshness.
- [x] Retain labelled historical usage after failed scans, distinguish copied locations from project lineage, and detect Git checkouts/content changes.
- [ ] Add durable usage registries, directory discovery/watchers, scan budgets/cancellation, cross-machine library coordination, and local-variant revision merging.
- [ ] Add a Git adapter and document lifecycle orchestration for status, commits, branches, conflicts, and reload. Existing tests demonstrate interoperability, not this application feature.
- [x] Add a revision-bound electrical connection projection and shared read-only report action, retaining all terminal attachments, self-loops, spare ends, empty cables, actual cores, and overview endpoints.
- [x] Export deterministic wire lists, terminal tables, and cable schedules as CSV with freshness guards, stable IDs, explicit draft states, Unicode/quoted/multiline labels, hierarchy paths, and independent golden fixtures.
- [ ] Add placed live pinout labels/templates, user-facing report/export controls, physical wire attributes/numbers, and verify a small system can be built from its documentation.

## 7. Scale and platform validation

- [x] Local release-build sweep of 100, 1,000, and 10,000 unique devices, with 1,000 local edits and complete undo checks per case.
- [ ] Establish an actual representative car-scale fixture and usable reference hardware budgets.
- [x] Add headless hierarchy probes for unrelated block growth and depths through the 256-level guard, preserving interface/cable invariants and undo correctness.
- [x] Probe 1/10/100 materialized instances sharing one bundled revision, with placement, validation, round-trip, external-edit/undo, and one-occurrence adoption measurements.
- [x] Add mixed-property inspection/preflight/commit/undo probes at 20/200/2,000 selected objects with correctness checks.
- [x] Probe shared-style updates, resolution, mixed graphical edits, and exact undo at 20/200/2,000 drawing objects.
- [x] Probe synthetic registry growth at 100/1,000/10,000 unbound entries with palette coverage and 1,000 direct-key routes per case.
- [x] Probe 100/1,000/10,000 routes with fixed-degree anchor movement, 1,000 edits, bounded bends, round trips, and complete undo.
- [x] Measure grouped fixed-degree anchor movement and separate layout preflight/commit/undo over 20/200/2,000 annotation origins.
- [x] Probe deterministic endpoint/midpoint snap queries over 100/1,000/10,000 graphical paths, documenting the initial linear scan and separate native/UI limits.
- [x] Measure 1,000 fixed-degree two-anchor half turns through 10,000 routes and quarter-turn annotation-position preview/commit/undo through 2,000 objects.
- [x] Measure report construction and three in-memory CSV encoders at 100/1,000/10,000 paired devices with individual cables; verify attachment coverage and deterministic round-trip outputs.
- [ ] Expand probes to large bound keymaps, nested reusable dependencies, visible rendering, libraries, and assets.
- [ ] Measure memory, cache invalidation, object visits, save/load IO, native frame times, and foreground response during background work.
- [ ] Add bounded soak/cancellation/failure cases and establish stable performance regression gates from measured variance.
- [x] Current core checks and examples executed on macOS/aarch64 with Rust 1.97.0.
- [ ] Execute the same core suites on Windows.
- [ ] Execute the same core suites on Linux.
- [ ] Choose supported OS versions, architectures, Linux display environments, and packages.
- [ ] Native app build, installation, launch, interaction, and package checks on every supported release target.

## Per-feature completion record

For each implementation slice, record the relevant contract/decision, completed behavior, unit and integration tests, regression cases, local commands/results, and any unverified platforms or limitations. Reuse existing fixtures and runners; extend them where the feature creates a new risk.

Current test owners:

- Domain invariants: [project tests](../crates/ecad-domain/tests/project_invariants.rs).
- Hierarchy and cable invariants: [hierarchy tests](../crates/ecad-domain/tests/hierarchy_contract.rs) and [cable tests](../crates/ecad-domain/tests/cable_contract.rs).
- Controller/conveyor persistence and history: [hierarchy workflow](../crates/ecad-adapters/tests/hierarchy_workflow.rs).
- Reusable revisions, ownership, and local ancestry: [instance contracts](../crates/ecad-app/tests/reuse_contract.rs), [local-origin contracts](../crates/ecad-app/tests/local_origin_contract.rs), and [reuse persistence](../crates/ecad-adapters/tests/reuse_persistence.rs).
- Action/keymap contracts: [registry/router tests](../crates/ecad-app/tests/action_contract.rs), [real invocation workflows](../crates/ecad-adapters/tests/action_workflow.rs), and [keymap persistence](../crates/ecad-adapters/tests/keymap_persistence.rs).
- Desktop bridge and frontend: [bridge contracts](../crates/ecad-bridge/tests/document_bridge.rs), [move lifecycle](../crates/ecad-bridge/tests/move_bridge.rs), [transform lifecycle](../crates/ecad-bridge/tests/transform_bridge.rs), [origin arrangement](../crates/ecad-bridge/tests/arrangement_bridge.rs), [drawing defaults](../crates/ecad-bridge/tests/defaults_bridge.rs), [annotation creation](../crates/ecad-bridge/tests/annotation_bridge.rs), [path creation](../crates/ecad-bridge/tests/path_bridge.rs), [browser workflows](../apps/desktop/tests/editor.test.mjs), and [core host requests](../crates/ecad-app/tests/desktop_surface_contract.rs).
- Electrical reports and CSV outputs: [projection/workflows](../crates/ecad-adapters/tests/connection_report_workflow.rs), [golden/escaping/persistence contracts](../crates/ecad-adapters/tests/reports/persistence.rs), and [shared action](../crates/ecad-adapters/tests/reports/actions.rs).
- Orthogonal transforms: [coordinate rules](../crates/ecad-domain/tests/transform_contract.rs), [connected workflows](../crates/ecad-adapters/tests/transform_workflow.rs), [failure/rollback cases](../crates/ecad-adapters/tests/transforms/failures.rs), and [shared action previews](../crates/ecad-adapters/tests/transforms/actions.rs).
- Snapping and exact previews: [snap rules](../crates/ecad-domain/tests/snap_contract.rs), [placement workflows](../crates/ecad-adapters/tests/placement_workflow.rs), and [shared M preview/commit](../crates/ecad-adapters/tests/placement/actions.rs).
- Origin layout and group movement: [layout workflows](../crates/ecad-adapters/tests/layout_workflow.rs), [failure/rollback regressions](../crates/ecad-adapters/tests/layout/failures.rs), and [shared action workflows](../crates/ecad-adapters/tests/layout/actions.rs).
- Whole conductor routes: [workflow contracts](../crates/ecad-adapters/tests/route_workflow.rs), [persistence/action/adoption regressions](../crates/ecad-adapters/tests/routes/persistence.rs), and [routed fixture](../crates/ecad-adapters/tests/fixtures/routed-conveyor-v8.json).
- Drawing defaults/styles: [workflow contracts](../crates/ecad-adapters/tests/style_workflow.rs), [persistence/compatibility contracts](../crates/ecad-adapters/tests/styles/persistence.rs), and [styled golden fixture](../crates/ecad-adapters/tests/fixtures/styled-overview-v8.json).
- Electrical properties: [inspection and bulk workflows](../crates/ecad-adapters/tests/property_workflow.rs) and [restriction/rollback contracts](../crates/ecad-adapters/tests/properties/restrictions.rs).
- Known-use indexing: [headless read contracts](../crates/ecad-app/tests/usage_index_contract.rs), [registered-file discovery](../crates/ecad-adapters/tests/known_usage.rs), and the existing Git workflow regression.
- Shared-library publication and persistence: [library contracts](../crates/ecad-adapters/tests/library_contract.rs) and [consuming-project workflows](../crates/ecad-adapters/tests/library/workflow.rs).
- Revision review/adoption: [adoption workflows](../crates/ecad-adapters/tests/adoption_workflow.rs) and [identity compatibility](../crates/ecad-adapters/tests/adoption/identity_contract.rs).
- History contracts: [session tests](../crates/ecad-app/tests/history_contract.rs) and internal overflow test.
- Transaction atomicity and session-token isolation: [transaction tests](../crates/ecad-app/tests/transaction_contract.rs).
- Saved checkpoints and reopen behavior: [saved-state tests](../crates/ecad-adapters/tests/saved_state_contract.rs).
- Guarded saves and file bindings: [document save tests](../crates/ecad-adapters/tests/document_save.rs).
- Reload policies and replacement validation: [document reload tests](../crates/ecad-adapters/tests/document_reload.rs).
- Persistent identities and explicit legacy conversion: [migration tests](../crates/ecad-adapters/tests/migration_and_identity.rs).
- Persistence fixtures and rejection cases: [persistence tests](../crates/ecad-adapters/tests/persistence_contract.rs).
- Git interoperability: [local Git workflow](../crates/ecad-adapters/tests/git_workflow.rs).
- Scale correctness and measurements: [scale example](../crates/ecad-adapters/examples/scale.rs).

## Multi-project workspace implementation

Follow the ordered [workspace and sheet task list](workspace-and-sheet-implementation.md), including the rework map for host/bridge lifecycle, project-scoped routing, paper input, explorers, tabs, profiles and Git/report caches.

- [x] Add headless ProjectWorkspace with independent Document<S> controllers, runtime handles, active selection, normalized-location keys and captured-project operations.
- [x] Verify same-lineage file copies, isolated history/dirty/save/reload state, reserved/failed Save-as, stale/dirty close, shared input replay protection and failed operations with real temporary files.
- [ ] Integrate the owner into the native host/bridge; desktop currently still has one project context.
- [x] Add default project/document/page navigation and an alternate electrical/component explorer for the currently open project.
- [ ] Add multiple project roots and selected-project context after native workspace integration.
- [ ] Add project-scoped sheet tabs and lifecycle/preview routing, with all-project close/quit protection.

Shared editor interaction and delivery sequence: [shared editor tabs plan](editor-tabs-plan.md). Its first bounded slice is implemented below; multiple template sessions and desktop multi-project integration remain pending.

## Drawing sheets and templates

Target corrected by [decision 0030](decisions/0030-sheet-first-project-documents.md): Project → Documents → Sheets, with direct template-backed sheet editing for every actual project drawing. The bounded desktop now edits directly on template-backed sheets; project properties/typed page creation are implemented; logical document management, multi-project host integration and page tabs remain pending.

- [x] Add logical drawing-document IDs, metadata, ordered ownership, transfer/rename/reorder commands and deterministic v9 ownership upgrade.
- [x] Add mandatory standard-v1 document default, bundled frame/live fields and strict v10 persistence with deterministic legacy upgrades.
- [x] Integrate the frame with a unified editable sheet canvas, paper Fit (including blank pages), source-unit input/tools and transient per-sheet cameras.
- [x] Preserve legacy sheets, source records and shared/unplaced views in a deterministic initial drawing document without renumbering or copying.
- [x] Offer explicit reviewed per-view sheet attachment for unplaced views and expose shared-view editing behavior; no silent load-time geometry copies.
- [x] Add reviewed independent schematic source creation through project-root/File/search actions, with exact combined view/sheet undo.
- [ ] Add bulk wrapping.
- [x] Replace the prototype Model view/read-only paper split with one editable template-backed sheet workspace and validated inverse placement input.
- [x] Resolve a basic standard frame/eight live fields for every drawing sheet in paper preview and numeric review, with small-paper/overflow diagnostics.
- [ ] Expand custom table/template editing and output preflight.
- [x] Make pages/sheets the default Project explorer, retaining electrical structure as an alternate mode, with stable selection/expansion and guarded page context menus.
- [x] Add the first shared sheet/template tab strip with retained camera/selection, runtime-scoped identity and shared project history; multi-project tabs and split panes remain pending.
- [x] Add schematic/cover/generated drawing-list roles and project-owned creation-template defaults; every page resolves a real bundled frame.
- [ ] Add richer overview/detail specialization and output drawing sets.
- [ ] Add off-sheet continuation representations tied to actual connectivity and stable target references.
- [ ] Keep symbol/component/footprint/template-definition editors separate from project sheet workspaces.
- [ ] Link hierarchical overview blocks to stable sheet identities and electrical interfaces independently of document ownership.
- [x] Include reusable sheets/title-block tables, scoped variables, company profiles and standard/draft/cover/contents layouts in [the feature scope](sheets-and-templates.md).
- [x] Implement eight typed project metadata fields, literal multiline values, exact history/rollback, strict schema v7 and v2–v6 empty-metadata upgrades.
- [x] Integrate File/menu/palette project-information editing with fixed modal bounds, portable saved fields, cancel/no-op redo behavior and local Rust/browser regressions.
- [x] Add personal/company profile persistence and explicit reviewed selective copy/update into project values, with independent history, observed-file conflict checks and native/test host path isolation.
- [x] Add stable ordered sheets, oriented paper/margins, unique drawing numbers, one optional scaled view placement, exact history and strict v8 persistence.
- [x] Integrate reviewed paper editing, blank sheets, reorder/remove and direct template-backed sheet navigation/editing, with source-record preservation and minimum-width browser regressions.
- [ ] Add multiple named drawing sets, multiple placements, interactive paper placement and unified bulk sheet properties.
- [ ] Add stable table/cell identities, split/merge/resize and bulk formatting.
- [ ] Add field bindings, sheet-specific entries, override/reset and missing/required-field diagnostics.
- [x] Add bundled standard/cover/drawing-list frames and explicit physical drawing-list pagination with live stable destinations.
- [ ] Add custom shared/draft templates and reviewed pinned-library adoption.
- [ ] Add portable logos, output preflight and reproducible historical issue output.

## Later scope

Visual-bounds alignment and edge-gap distribution, retained arrays, advanced drawing constraints, advanced image transforms, complete output conventions, dimensionally accurate DXF layout, and STEP/manifest handoff remain in the product scope. Introduce each with its own executable slice and tests; they are not part of the current headless foundation.

## Source repository

Local branch `main` is initialized and `origin` points to `https://github.com/a-g-child/ECAD.git`. `main` has been pushed and tracks `origin/main`. Repository setup does not imply that application-level Git integration or hosted CI has been implemented.

Frame slice: see [decision 0033](decisions/0033-bundled-sheet-frame.md), [frame workflows](../crates/ecad-adapters/tests/sheet_frames.rs) and sheet bridge/browser regressions. Direct sheet input and per-view reviewed attachment are now implemented; bulk wrapping and multi-project host integration remain unchecked.

Editable sheets: [decision 0034](decisions/0034-editable-sheet-workspace.md), [sheet-context bridge regressions](../crates/ecad-bridge/tests/sheet_editor_bridge.rs) and [scaled editing/attachment workflows](../apps/desktop/tests/sheet-editing.mjs). Native execution on Windows/Linux remains unverified.

Explorer slice: [decision 0035](decisions/0035-project-page-and-electrical-explorers.md), [bridge contracts](../crates/ecad-bridge/tests/explorer_bridge.rs) and [browser workflows](../apps/desktop/tests/explorer.mjs). One desktop project/root is supported; multi-project host integration, document management and page tabs remain pending.

Project-page creation: [decision 0036](decisions/0036-project-template-defaults-and-typed-pages.md), [project/default/list workflows](../crates/ecad-adapters/tests/project_pages.rs), [typed bridge contracts](../crates/ecad-bridge/tests/project_creation_bridge.rs) and [project-menu browser workflows](../apps/desktop/tests/project-pages.mjs). Project schema v11 preserves v2–v10 input; actual PDF generation, annotations/outlines, custom template authoring and native Windows/Linux execution remain pending.

## Consolidated template library/editor

See [decision 0037](decisions/0037-library-template-editor-workspace.md) and [requirements/task sequence](template-editor-plan.md). Headless layouts and local immutable template publication are implemented; project bundles and preservation capture are implemented; saved-reference assignments and saved-only desktop controls are implemented; a bounded independent template editor UI is implemented; interactive table authoring remains planned.

- [x] Add immutable template-variant bodies with typed IDs, explicit content bounds and validated structured table/cell partitions, including unequal rows/spans and literal/known-field text runs.
- [x] Add strict standalone template-variant schema v1 serialization and route existing sheet frames through project-independent legacy layout projection, preserving exact geometry/tiny-sheet behavior.
- [x] Publish complete immutable template revisions with explicit recommendations, strict library schema v1, observed-version saves and cooperating-writer coordination; failed writes/reloads retain state and storage rejects history rewrites.
- [x] Bundle/import complete current template bodies with exact project undo/rollback and strict canonical schema v12; reopen offline without the library.
- [x] Capture legacy sheet layouts and unused document/creation defaults deterministically, retaining paper, geometry and explicit override/inheritance intent in a closed revision-bound proposal.
- [x] Migrate normal desktop assignments/defaults to saved references with stable inherited variants; protect in-use revisions and reject invalid paper/variant changes and transfers.
- [x] Restrict sheet/project-default selectors to saved variants and make paper/margins read-only; retain source placement/scale editing and historical tiny-sheet recovery.
- [x] Carry portable PNG assets through template revision publication and project bundling.
- [ ] Extend dependency closure for separately reusable title-block definitions.
- [x] Store paper/margins and retained title-block structure in saved variants, with validated read-only sheet projections.
- [ ] Complete standard-profile provenance and the separate title-block authoring workflow.
- [x] Add Libraries access, a separate template editor view, independent draft history/publication, contextual ribbon and exact template/cell-content properties.
- [ ] Extend editor properties to full table geometry, shared styles, anchors and multiple selections.
- [ ] Add ISO/ANSI paper/profile presets with verified edition-specific layout rules and Custom provenance.
- [x] Add exact numeric table sizing, grid cell splits, rectangular merges with reviewed content policy, aligned-boundary edits, stable identities and editable multiline/variable runs.
- [x] Add direct rectangular cell selection, move/size grips, aligned-boundary drags and contextual row/column insertion with closed preview commits.
- [ ] Add/remove whole tables, localized span-aware resizing and reviewed custom sheet-entry value mapping.
- [x] Implement saved-only desktop assignment with deterministic legacy preservation and project bundling.
- [ ] Complete reviewed bulk revision adoption and custom value mapping.

Template foundations: [layout/partition regressions](../crates/ecad-domain/tests/template_layout.rs) and [standalone format checks](../crates/ecad-adapters/tests/template_variants.rs). The first independent editor is described below; encoding alone does not publish a variant or make it selectable.

Template foundation validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (41 browser workflows) and `cargo xtask desktop` passed, including nine new headless layout/serialization checks. The browser harness required loopback permissions outside the filesystem sandbox. Native Windows/Linux execution and template-editor interaction remain unverified.

Template publication: [decision 0038](decisions/0038-closed-template-revision-publication.md), [real-file catalogue/publication checks](../crates/ecad-adapters/tests/template_library.rs) and [offline executable example](../crates/ecad-adapters/examples/template_library.rs). Library publication is outside project history. Project import/bundling and preservation capture are implemented below; actual assignment migration, editor lifecycle and saved-only assignment remain pending.

Template publication validation (macOS/aarch64): `cargo xtask full` passed, including ten new template-publication checks and the thirteen existing subsystem-library checks. `cargo run --offline --locked -p ecad-adapters --example template_library` also passed. This is a headless storage/application change; UI/native interaction suites were not rerun. Project schema and sheet controls remain unchanged.

Project template bundles: [decision 0039](decisions/0039-project-template-bundles-and-legacy-capture.md), [bundle/capture regressions](../crates/ecad-adapters/tests/project_template_bundles.rs) and [offline example](../crates/ecad-adapters/examples/project_templates.rs). Explicit saves now write strict v12, retaining v2–v11 readers and historical fixtures. This captures preserved bodies without silently adopting them; saved-template sheet assignment and its UI remain pending.

Project bundle validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (41 browser workflows) and `cargo xtask desktop` passed, including seven new bundle/capture regressions. `cargo run --offline --locked -p ecad-adapters --example project_templates` passed. V12 canonical fixtures retain all earlier v11 fixtures/readers. Native Windows/Linux execution and a template-editor UI are not covered by these checks.

Saved template assignments: [decision 0040](decisions/0040-saved-template-assignments-and-inherited-variants.md) and [seven migration/assignment regressions](../crates/ecad-adapters/tests/template_assignment_migration.rs). Current desktop loads migrate in memory before the clean checkpoint; explicit saves write v13 with exact saved pins/inherited variants, and observed-byte conflicts remain protected. Standalone retained legacy bodies use v2 eligibility while ordinary v1 output stays unchanged. Template editor/ribbon/properties and interactive table authoring remain pending.

Validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (42 workflows) and `cargo xtask desktop` passed. Older v12 fixtures/readers are retained alongside canonical v13 fixtures. Browser migration tests use temporary project files and real Rust state; native Windows/Linux and output/font parity remain unverified.


Independent template editor: [decision 0041](decisions/0041-independent-template-editor.md), [headless history/publication checks](../crates/ecad-adapters/tests/template_editor.rs), [bridge lifecycle regressions](../crates/ecad-bridge/tests/template_editor_bridge.rs) and [real browser workflows](../apps/desktop/tests/template-editor.mjs). Library Save and project import have separate histories. Exact custom paper/content bounds and multiline cell captions/literal/variable runs are editable; numeric table geometry and split/merge/resize follow below; standard profiles and bulk adoption remain pending.

Independent editor validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (44 browser workflows) and `cargo xtask desktop` passed. Six new headless/bridge workflows cover draft history, durable failures, stale contexts, pending fields, explicit import and closed-editor guards. Browser checks cover the actual separate editor, multiline properties, fixed minimum-window bounds and independent publication/history. Native checks compile/lint the available host; they are not native interaction automation or Linux/Windows execution.


Structured template table tools: [decision 0042](decisions/0042-structured-template-table-edits.md), [domain regressions](../crates/ecad-domain/tests/template_table_edit.rs), [bridge history/publication checks](../crates/ecad-bridge/tests/template_table_bridge.rs) and [browser workflows](../apps/desktop/tests/template-tables.mjs). Exact numeric edits preserve full partitions, typed contents and stable survivor identities. Pending table/inspector proposals have separate ownership. No persistence schema change or automatic project adoption is introduced.

Structured table validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (46 browser workflows) and `cargo xtask desktop` passed. Four new domain regressions and two bridge workflows cover partitions, identities/content policies, extreme geometry, exact history/publication and pending-field ownership. Two browser workflows cover real dialogs, blank-cell content creation, error retention, cancellation/redo, publication and minimum-window bounds. Native Linux/Windows execution and native interaction automation remain unverified.


Direct template interaction: [decision 0043](decisions/0043-direct-template-table-interaction.md), [band insertion regressions](../crates/ecad-domain/tests/template_table_insert.rs), [closed-gesture bridge checks](../crates/ecad-bridge/tests/template_table_gestures.rs) and [pointer browser workflows](../apps/desktop/tests/template-table-interactions.mjs). Range selection closes over merged spans and feeds merge review. Drag previews retain original targets and commit exact validated bodies; contextual plus buttons grow rows/columns while preserving bottom/right placement. Scene/camera/selection remain transient and project/sheet pins do not change.

Direct interaction validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (49 browser workflows) and `cargo xtask desktop` passed. Three new domain tests cover span-aware band insertion and anchor/overflow/identity failures; three bridge workflows cover retained preview bodies and token/target/cancellation boundaries. Three browser workflows cover rectangular/merged-cell selection, resize/move/outer edges, zoom-stable controls, keyboard-accessible plus buttons, stable inserted identities and delayed/invalid/cancelled releases. Native Windows/Linux execution and native interaction automation remain unverified.


Template margins: [decision 0044](decisions/0044-template-margin-controls-and-snapping.md), [domain regressions](../crates/ecad-domain/tests/template_margins.rs), [bridge history/preview checks](../crates/ecad-bridge/tests/template_margin_bridge.rs) and [browser workflows](../apps/desktop/tests/template-margins.mjs). Pointer moves/outer resizes snap to the corresponding margin border with validated feedback and Alt bypass. General margin edits all four sides; the visible fitting option translates tables/intersects content without scaling cells. Numeric placement remains exact and click-only handles preserve it. No schema change, persistent attachment or implicit project adoption is introduced.

Margin validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (51 browser workflows) and `cargo xtask desktop` passed. Four new domain tests cover border/corner/tie/tolerance/extreme geometry and fitting; two bridge workflows cover snap feedback, numeric/bypass semantics, captured-edge protection and complete saved history. Two browser workflows cover shared/mixed margins, fitting, rejected edits, drag feedback, Alt/numeric alternatives and click-only placement preservation. The click-only regression also passed in a final targeted browser run. Native Windows/Linux execution and native interaction automation remain unverified.

### Template text and vector artwork

- [x] Retained stable artwork identities; multiline literal/variable text, rectangles, ellipses and coherent line/polylines in exact paper units.
- [x] Template ribbon/command-search Artwork action, explorer/canvas property access, property-based creation/edit/removal with one Apply/Undo and pending-field guards.
- [x] Explicit font, text height, outline width and colour; paper geometry/anchor validation, content-sized free text, artwork behind title-block tables.
- [x] Shared typed variable resolution from each project/document/sheet; independent template bodies never store resolved project values.
- [x] Strict nested variant v3 artwork persistence, existing v1/v2 encoding preserved for artwork-free bodies; project/library round trips and table-edit preservation.
- [x] Two-point pointer drawing and whole-object dragging (see pointer tools below).
- [ ] Artwork snapping/transform tools, fills and arcs.

Validation: added adapter/domain integration coverage for all shapes, malformed/duplicate/out-of-paper geometry, unknown fields, version rejection, exact canonical round trips and per-sheet variable resolution; bridge regression covers Apply/Undo/Redo, failed edits, table preservation and library saves. Browser workflow covers multiline bindings, all shapes, exact polyline edits, validation, Revert, history and saved-template reopen. See decision 0045 for first-slice limits.

Local verification for this slice: `cargo xtask full`, `cargo xtask ui` (52 browser workflows), and `cargo xtask desktop` passed on macOS/aarch64. Browser tests use the real Rust loopback host; desktop checks are host build/lint checks, not native interaction automation. Windows/Linux runtime validation remains pending.

### Template artwork pointer tools

- [x] Registered text/line/rectangle/ellipse drag placement and whole-object movement, accessible through the template ribbon and command search.
- [x] Checked paper geometry, reverse box drags, retained line endpoint order, complete local path/text/style preservation during movement.
- [x] Shared revision/target-bound retained previews, guarded armed tools, coalesced pointer updates, exact final-release commits, Escape/capture-loss cancellation and coherent history.
- [x] Domain geometry/failure regressions, bridge arming/dirty guards/history/token/retarget tests, and Rust-backed browser placement/movement/delayed-release/cancel/invalid-release workflow.
- [ ] Multi-click polyline drawing, pointer resizing and vertex handles, artwork snaps and advanced image transforms.

See [decision 0046](decisions/0046-template-artwork-pointer-tools.md). Existing numeric properties and variable text editing remain available after placement.

Pointer-tool validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (53 browser workflows), and `cargo xtask desktop` passed. New coverage includes two domain regressions, two retained-gesture bridge workflows and a browser workflow covering every primitive, delayed movement release, click-only redo preservation, armed cancellation and invalid release. Desktop checks are host build/lint, not native interaction automation; Windows/Linux runtime validation remains pending.

### Contextual template selection — first integration slice

- [x] One typed editor selection for cell ranges, artwork and paper; gesture controllers consume projections or read the current selection.
- [x] Automatic contextual inspector; selecting artwork clears table handles, selecting cells clears artwork highlight, blank paper/canvas Escape clears selection.
- [x] Explicit full-cell template hit areas protect table selection over background artwork.
- [x] Stable-ID reconciliation after undo/delete/reopen; pending property edits remain protected.
- [x] Add shared contextual field completion with captured proposals, validation recovery and selection handoff.
- [x] Add typed template selection and shared core Split/Merge eligibility.
- [ ] Retire transitional Apply/Revert/catalog surfaces as insertion tools replace them.
- [x] Simplify Split/Merge and paper presets.
- [ ] Continue shared drawing/text extraction and click-to-place image insertion; shared portable image controls and persistence are implemented below.

The numeric artwork-management surface remains transitional. No document schema, library publication or project adoption semantics change in this slice.

Contextual-selection validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (54 browser workflows), and `cargo xtask desktop` passed. The new browser reproducer covers cell interiors overlapping artwork, automatic inspector switching, explorer/right-click targeting, blank-paper/Escape deselection, pending-field protection and unchanged undo semantics. A final focused run also verified cancellation of a cell-range gesture restores the previous artwork selection. Native interaction automation and Windows/Linux runtime checks remain pending.


### Contextual property completion

- [x] Complete contextual fields on Enter, Tab/blur, select and checkbox changes; preserve multiline Enter and IME composition.
- [x] Capture exact proposal/target/revision before asynchronous commit; deduplicate commits and defer pointer selection until validation succeeds.
- [x] Preserve invalid fields and the original selection; Escape reverts staged fields without changing committed history.
- [x] Restore inspector focus after completion and protect global shortcuts while controls are locked.
- [x] Keep numeric artwork catalog structural edits staged and explicit Apply/Revert available as fallback.

Coverage: [field completion workflow](../apps/desktop/tests/template-property-completion.mjs) and updated [contextual selection regression](../apps/desktop/tests/template-selection.mjs). Shared schematic adoption and selection-aware Rust action eligibility remain later work; persistence and publication contracts are unchanged.

Field-completion validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (55 browser workflows), and `cargo xtask desktop` passed. New coverage includes Enter/Tab completion, multiline/IME protection, invalid-selection recovery, redo retention and delayed commits with rapid target changes. Native host checks build/lint only; Windows/Linux runtime validation remains pending.


### Contextual structural tools and paper presets

- [x] Separate typed template selection in action context; read-only Rust availability drives ribbon/palette and dispatch revalidates targets.
- [x] Single-cell/contiguous-column splits commit atomically; bounded subdivision counts preserve exact identities, contents and undo.
- [x] Rectangular-only merge, deterministic spatial survivor, selected targets without redundant selectors, and content choices only when needed.
- [x] Paper family/size/orientation/general margin controls; exact custom geometry and individual margins under Advanced, with no drawing scaling.
- [x] Domain/bridge/browser regressions for invalid selections, stale/mismatched targets, column history, preset/custom preservation and library reopen.

See [decision 0047](decisions/0047-contextual-table-actions-and-paper-presets.md). Existing property Apply/Revert fallback, artwork management and numeric table placement remain available. Standardized margin profiles and native Windows/Linux execution remain pending.

Contextual-tool validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (57 browser workflows), and `cargo xtask desktop` passed. Desktop checks are host build/lint checks, not native interaction automation or Windows/Linux runtime validation.


### Shared previews and click placement

- [x] One reusable latest-preview queue for template gestures and schematic annotation placement, with coalescing, stale-response suppression and finish draining.
- [x] Template line/rectangle/ellipse start–finish clicks with anchor feedback; preserve drag placement and whole-artwork movement.
- [x] Accept schematic text finish while a preview is loading; validate the final text/position and retain invalid input for correction.
- [x] Regression workflows for delayed canvas clicks, delayed numeric/text finish, invalid final proposals, cancellation, exact history and anchor cleanup.
- [x] Inline template text/variable placement.
- [x] Successive-vertex template paths.
- [x] Shared font-family/colour controls for existing template artwork, schematic properties and defaults.
- [ ] Further tool extraction and additional style capabilities.

See [decision 0048](decisions/0048-shared-preview-queue-and-click-placement.md). Ordered schematic path intents remain separate from replaceable pointer previews. Persistence and electrical connectivity are unchanged.

Shared-preview validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (60 browser workflows), and `cargo xtask desktop` passed. Native desktop checks build/lint the available host; native interaction automation and Windows/Linux runtime testing remain pending.


### Inline template text placement

- [x] Click an anchor, then edit multiline literal/variable runs beside it inside a bounded canvas overlay.
- [x] Reuse the existing run controls; notify preview owners after updating the typed run value.
- [x] Preview complete text proposals without document edits; Place/Ctrl+Enter commits one retained token and one undo entry.
- [x] Protect composition, reject blank/unknown runs, retain invalid text for correction, and cancel without losing redo.
- [x] Cover bridge validation/history and browser live preview, delayed completion, viewport bounds, drag compatibility and library reopen.

See [decision 0049](decisions/0049-inline-template-text-placement.md). Free text derives visible and hit bounds from contents/font/line count; only its anchor and appearance are edited. Legacy extents remain stored hints. See [decision 0054](decisions/0054-content-sized-template-text.md). Persistence, template pins and electrical geometry are unchanged.

Inline-text validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (61 browser workflows), and `cargo xtask desktop` passed. A final focused inline workflow and frontend build also passed after refining focus restoration on invalid placement. Desktop checks are host build/lint, not native interaction automation; Windows/Linux runtime validation remains pending.


### Multi-point template paths

- [x] Registered ribbon/palette Path action; successive clicks, Backspace revision, Enter finish and Escape cancellation.
- [x] Shared schematic/template path key policy with composition and repeat protection.
- [x] Complete ordered vertex previews preserve rapid clicks across delayed responses; hover remains a visual guide.
- [x] Checked signed paper coordinates, closed outlines, 2–4096 vertex bounds, invalid-preview token rejection and recoverable invalid drafts.
- [x] Whole-object movement, numeric vertex editing, exact single-step history and saved-library reopen using existing polyline persistence.

See [decision 0050](decisions/0050-template-multi-point-paths.md). Template snapping, numeric placement, orthogonal constraints and pointer vertex handles remain pending; these paths do not affect electrical topology.

Path validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (62 browser workflows), and `cargo xtask desktop` passed. Desktop checks cover host build/lint; native interaction automation and Windows/Linux runtime validation remain pending.


### Shared appearance controls

- [x] Reuse generic font-family and named RGB choices alongside exact custom values across template artwork, schematic properties and drawing defaults.
- [x] Preserve mixed selection, inherited/explicit ownership, existing validation and each owner's commit/undo rules.
- [x] Treat exact/preset controls as one contextual focus group; preserve invalid drafts for correction.
- [x] Keep multiline font requests and bounded pane layout; cover behavior through real Rust-backed browser workflows.

See [decision 0051](decisions/0051-shared-appearance-controls.md). Font weight/style, advanced colour selection, table-cell typography and native font/output parity remain pending.

Appearance validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (64 browser workflows), and `cargo xtask desktop` passed. The inline overlay regression now waits for its resize-observer layout before checking bounds. Desktop checks cover host build/lint; native interaction automation and Windows/Linux runtime validation remain pending.

- [x] Merge defaults to retaining the top-left cell’s caption and contents, including blanks; combining other contents is opt-in. Browser regression covers the default, reverse selection, explicit combine and exact undo.

Merge-default validation: `cargo xtask full`, `cargo xtask ui` (64 workflows), and `cargo xtask desktop` passed on macOS/aarch64.

- [x] Inset template properties by 12 px and give schematic property rows consistent 12 px side padding with more vertical spacing, without changing pane tracks.

Property-spacing validation: `cargo xtask full`, `cargo xtask ui` (64 workflows), and `cargo xtask desktop` passed on macOS/aarch64; the template properties screenshot was visually reviewed at 960 × 640.


### Collapsible workspace panes

- [x] Shared independent explorer/properties collapse state across project and template editors; accessible header buttons and labelled reopening rails.
- [x] Registered View/menu/palette actions, revision/replay guards and separate workspace state without document edits.
- [x] Preserve mounted draft controls and scroll, reveal explicitly requested properties/explorers, and protect active tools and pending template fields.
- [x] Bridge and browser coverage for action availability, no-history behavior, keyboard reopening, retained drafts and template/small-window layouts.

See [decision 0052](decisions/0052-collapsible-workspace-panes.md). Session visibility is implemented; persistent preferences, adjustable widths and docking remain pending.

Pane validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (66 browser workflows), and `cargo xtask desktop` passed. The both-collapsed workspace screenshot was visually reviewed. Desktop checks cover host build/lint; native interaction automation and Windows/Linux runtime validation remain pending.


- [x] Replace named colour preset menus with shared native visual pickers for template artwork, schematic drawing properties and drawing defaults. Retain optional exact hex entry, distinguish mixed/invalid values and route accepted changes through existing history/validation. Browser coverage exercises staged versus accepted events, mixed-selection undo, invalid-field repair, hex synchronization and default cancellation. Native OS chooser interaction remains a separate manual validation item.

Colour-picker validation: `cargo xtask full`, `cargo xtask ui` (66 browser workflows), and `cargo xtask desktop` passed on macOS/aarch64. Defaults swatch layout was visually reviewed at 960 × 640. Native chooser interaction and Windows/Linux runtime validation remain pending.


### Inline template variables

- [x] Replace stacked content rows with one multiline text/variable field in template cells, artwork properties and canvas text creation.
- [x] Shared button/right-click grouped variable picker with captured caret/range, cancellation, focus restoration and isolated keyboard handling.
- [x] Reversible placeholder notation preserves literal lookalikes and unchanged legacy runs; typed bindings remain core-validated with unchanged persistence.
- [x] Cover native textarea insertion undo/redo, IME, invalid bindings, literal escaping, exact proposal runs, coherent creation and existing save/reopen workflows.

See [decision 0053](decisions/0053-inline-template-variable-editing.md). Rich-text chips, new variable scopes and schematic typed annotations remain pending; native webview text-history parity requires platform validation.

Inline-variable validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (68 browser workflows), and `cargo xtask desktop` passed. The grouped picker screenshot was visually reviewed. Native webview text-history/composition behavior and Windows/Linux runtime validation remain pending.

### Table text formatting and measurement units

- [x] Independent caption/content font, physical height, bold/italic, colour and alignment; template defaults and per-cell overrides with reset.
- [x] Shared-range formatting edits preserve other properties and use coherent undo; split copies formatting and merge keeps primary formatting.
- [x] Versioned template v4 appearance with legacy unstyled canonical bodies retained and pinned revisions unchanged.
- [x] Shared exact dimension fields default to mm; decimal inches and µm preferences, explicit unit suffixes, sub-resolution rejection and unchanged rounded-value preservation.
- [x] Apply units to template/paper/table/artwork fields, drawing placement/property fields and defaults, independently of geometry/history and paper family.
- [ ] Fractional inches/mils, portable font/output parity and native Windows/Linux runtime verification.

See [decision 0055](decisions/0055-table-text-styles-and-measurement-units.md). Validation on macOS/aarch64: `cargo xtask full`, `cargo xtask ui` (70 workflows), and `cargo xtask desktop` passed. Additional pinned-sheet persistence and bold/alignment assertions passed in focused adapter/browser runs; final all-target Clippy and formatting checks passed. Native Linux/Windows runtime and font/output parity remain unverified.

### Compact font palette and blanket table formatting

- [x] Compact shared palette for family, style, physical height, bold/italic, colour, alignment and inherited-property reset.
- [x] Single-cell caption/content palettes; one mixed-value palette applies changed properties to both channels across multi-cell selections.
- [x] Explicit whole-table selection in the explorer, with pending-field guards, current membership resolution and no ambiguous text-content editor.
- [x] Preserve unrelated formatting, contents, existing schema and one-step undo; regression coverage includes reset, whole-table edits and save/reopen.

See [decision 0056](decisions/0056-compact-font-palette-and-blanket-table-formatting.md).

Palette validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (70 workflows), and `cargo xtask desktop` passed. Final focused coverage also verifies whole-table merge-to-one-cell/undo and final frontend type checking. Native Windows/Linux picker behavior remains unverified.

- [x] Use **Default** in interface text instead of **Inherited**; offer each palette property through **Default…**, and keep explicit Default choices available alongside mixed style/alignment states. Regression checks cover individual font/alignment defaults and exact undo without changing other formatting.

Default-label validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (70 workflows), and `cargo xtask desktop` passed. The table structural regression now waits for the new draft before capturing identities, rather than accepting the previous template’s identical cell count.

### Shared font palette across editors

- [x] One capability-aware palette and font-family list for table caption/content, template text artwork, schematic text properties and drawing-default fonts.
- [x] Preserve custom/multiline families, exact physical heights, mixed selections and owner-specific commit/cancel behavior; hide unsupported formatting controls.
- [x] Schematic font/height assignments and Default resets share a validated, revision-guarded batch with one undo step. Invalid changes fail atomically; inapplicable route properties are skipped.
- [x] Keep drawing-wide colour/stroke controls outside the font-only adapter, and retain explicit artwork/default values where no parent default exists.

Shared-palette validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (70 workflows), and `cargo xtask desktop` passed. Bridge regression covers compound edits, Default resets, mixed applicability, stale/invalid rejection and exact undo/redo. Native Windows/Linux interaction remains unverified.

### Row-specific table layout and contextual column insertion

- [x] Replace ribbon Resize with registered Layout dialog: row selector, dynamic per-row column counts and explicit acknowledgement of cell removal.
- [x] Core repartitioning retains outer bounds, surviving identities/content/styles, exact no-op behavior and complete undo/redo; validates counts, collapsed geometry, fresh IDs and revision guards.
- [x] Fit contextual column insertion within existing width so wide/repeated additions remain usable at margins; position plus controls beside the actual selection. Retain row/numeric insertion behavior and pointer/numeric resizing.
- [x] Local domain, bridge and browser regressions cover unequal rows, spans, invalid/removal rejection, cancellation, stable identities and exact history.

See [decision 0057](decisions/0057-row-specific-table-layout.md).

Row-layout validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (71 browser workflows), and `cargo xtask desktop` passed. Browser regressions include dynamic row fields, explicit removal acknowledgement, cancellation/no-op history, repeated fitted columns and control placement beside lower-row selections. Native Windows/Linux interaction remains unverified.


### Portable pictures — first shared slice

- [x] PNG browsing and local-copy insertion for schematics, template artwork and individual table cells; no dependency on the source file after import.
- [x] Shared import/property controls and renderer, including transparency, exact placement dimensions and contain/cover/stretch fit; contextual replacement/removal and coherent history.
- [x] Schematic movement and exact undo; template artwork movement and cell-bound resizing use existing geometry workflows. Unsupported schematic rotation/mirroring is disabled centrally.
- [x] Versioned, content-addressed embedded asset tables: project v14 for schematic pictures, nested template v5 for pictures. Older bodies retain their existing encoding.
- [x] Codec bounds/corruption checks, deduplication, old-schema rejection, save/reopen, stale/invalid/no-op edits, removal/undo, cell splitting and publication regressions.
- [x] Shared JPEG and static SVG import with original copied bytes, vector preservation, verified MIME and versioned format gates (project v15/template v6).
- [x] Exclusive text/picture cell edits, applicable font controls, coherent switching/undo and lossless legacy mixed-cell resolution.
- [ ] Clipboard/drop, click placement, crop handles, rotation, opacity/locking, asset-handle transport and binary-sidecar packaging.

See [decision 0058](decisions/0058-portable-pictures.md) for packaging tradeoffs and [decision 0059](decisions/0059-image-formats-and-exclusive-cells.md) for extended formats and exclusive cells.


### Cell text layout and justification

- [x] Above/inline caption choice with exact configurable separator, shown only when caption and content exist.
- [x] Whole-block left/centre/right and top/middle/bottom justification, independent caption/content fonts and explicit multiline flow.
- [x] Shared single-cell/range/table/default controls, mixed values, per-property Default, picture-cell exclusion and coherent undo/redo.
- [x] Versioned template v7 layout fields, preserved older canonical bodies, real sheet/default resolution and project bundling.
- [x] Local invariant/persistence/bridge and browser regressions for invalid/stale edits, range changes, blank lines, measured justification, overflow and publication.

See [decision 0060](decisions/0060-cell-text-layout-and-justification.md). Automatic wrapping, word-spacing justification and native font/output parity remain future work.

Cell-layout validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (79 browser workflows), and `cargo xtask desktop` passed. Final frontend build and focused empty-separator/reset/undo coverage also passed. Native Windows/Linux runtime and font/output parity remain unverified.


### Contextual cell inspector organisation

- [x] Text cells show compact collapsible Text/Layout/Style groups; picture cells show only applicable picture controls. Picture insertion stays on the shared ribbon action.
- [x] Reuse one property-section control, preserve expanded state across rerenders/selections and retain inspector scrolling for same-target edits.
- [x] Compact text editors, content-sized labels and errors, full-width caption editing and no empty picture/import area in text cells.
- [x] Browser regression covers grouping, applicability, bounds, pending text, collapsed-state retention, image insertion/undo and scroll preservation; text/picture screenshots reviewed locally.

Cell-inspector validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (80 browser workflows), and `cargo xtask desktop` passed. Text/picture screenshots were reviewed; native Windows/Linux interaction remains unverified.

- [x] Move static control guidance to shared hover tips/accessibility descriptions; remove explanatory paragraphs from inspectors and related dialogs while preserving values, validation and content-loss decisions.

Hover-help validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (80 browser workflows), and `cargo xtask desktop` passed. Regression checks verify removed hint rows, retained hover/accessibility guidance, selection summaries and existing edit/history behaviour.

## Shared visual-editor tabs

- [x] Add one editor-neutral tab strip for open project sheets and a retained template session, with compact sheet opening and open-editor overflow access.
- [x] Retain per-sheet camera/selection, guard navigation, and support closing views without deleting sheets or discarding project edits; keep a deliberate all-tabs-closed workspace empty across snapshots.
- [x] Separate open/active template state, preserving independent template history and native dirty protection while project Save/Undo operate on the project.
- [x] Register activation, close, cycling and reordering through the shared dispatcher/input stream; support manual keyboard tab focus/activation, drag reorder and menu/palette reorder.
- [x] Complete valid contextual fields before activation; retain invalid/staged proposals and unfinished tools. Provide Save revision / Discard draft / Cancel for dirty template-tab close.
- [x] Add bridge and Rust-backed browser regressions for identity, lifecycle, history isolation, retained view state and bounded shared layout.
- [ ] Expand to several independent template draft sessions.
- [ ] Integrate multiple desktop projects, durable tab/layout restore and later editor kinds as their real controllers are implemented.

See [decision 0061](decisions/0061-shared-editor-tabs.md). Symbol, pinout and other visual editors will use the shared tab presentation with their own controllers and contextual surfaces; this slice does not implement those editors. Desktop remains limited to one project and one template draft. Native project replacement still requires resolving aggregate dirty state.

Tab validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (83 Rust-backed browser workflows), and `cargo xtask desktop` passed. Narrow-window mixed-editor layout was visually reviewed in `target/ui/editor-tabs.png`. Desktop checks cover frontend build/type checks and native host formatting/Clippy; browser tests do not establish native interaction behavior. Windows/Linux runtime validation remains pending.

## Shared text attributes and primitive tools

- [x] Expose font family, height, bold, italic, colour and horizontal/vertical alignment consistently for sheet annotations, standalone template text and caption/content channels through the common palette.
- [x] Share literal/variable content input, IME/caret/undo behavior and SVG font attributes; keep caption-specific block layout and owner-specific field bindings separate.
- [x] Add sparse, typed text formatting with exact per-property inheritance/reset/undo and versioned project-v16/template-variant-v8 persistence; preserve old canonical bodies and published revisions when unused.
- [x] Share click–click/drag recognition and checked primitive geometry across schematic line/rectangle tools and template line/rectangle/ellipse tools; remove the old template-specific primitive gesture branch.
- [x] Keep closed final-preview tokens, snapping/source coordinates, stroke presets and one-command history behind the existing core controllers.
- [x] Add cross-editor text, versioning/history and primitive gesture regressions through the real Rust bridge.

See [decision 0062](decisions/0062-shared-text-and-primitive-tools.md). Standalone text remains one content block, without captions. Symbol/pinout editors must reuse these modules when implemented. Schematic ellipses and a broader shared multi-point/transform interaction controller remain separate capabilities.

Shared-tool validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (86 real Rust-backed browser workflows), and `cargo xtask desktop` passed. Cross-editor controls were visually reviewed in `target/ui/shared-text-attributes.png`. The desktop gate passed when rerun sequentially after an earlier concurrent build ended with exit 137. Native interaction automation and Windows/Linux execution remain unverified.

## Shared editor pane host — first layout slice

- [x] Shell-owned explorer/center/inspector slots with retained sheet/template content, one pair of pane headers/collapse controls and no template overlay grid.
- [x] Active editor region/pane labels, focus routing and editor-specific selection/zoom status; inactive rendering cannot overwrite the footer.
- [x] Common displayed SVG zoom scale, with empty-sheet zoom omitted; document geometry/history remain unchanged.
- [x] Verify pane identity, status isolation, retained cameras, pending-field/dirty-close guards, collapsed panes and narrow-window bounds through the local UI suite.
- [x] Record local full/UI/desktop check results.

Follow [the task list](ui-layout-tasklist.md) and [decision 0063](decisions/0063-shared-editor-pane-host.md). Inspector/field convergence, ribbon simplification and orchestration extraction remain later slices.

Shared-pane validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (86 Rust-backed browser workflows) and `cargo xtask desktop` passed. Template canvas assertions now scope to the template preview because the accessible editor region contains retained content for both editors. Narrow-window layout reviewed in `target/ui/editor-tabs.png`. Browser checks do not establish native interaction parity; native Windows/Linux validation remains pending.

## Consistent inspector sections — layout and field-input slice

- [x] Shared applicable Content/Appearance/Geometry/Object groups for sheet properties and selected template artwork/pictures; cell-specific Layout remains contextual.
- [x] Extract sheet inspector projection/state from report rendering; preserve per-editor expansion and same-target scroll across rebuilds/tab changes.
- [x] Share field key/composition/choice/revert/focus policy, retaining sheet Enter/Apply and template contextual completion; validation failure focuses the original field.
- [x] Capture original sheet selection/revision in property callbacks; retain typed applicability, inheritance/reset and exact command history.
- [x] Complete required full/UI/desktop verification and record results.
- [x] Extend automatic sheet completion across selection/tab changes with atomic proposals and pending-input lifecycle protection (decision 0065).

See [decision 0064](decisions/0064-consistent-inspector-sections.md) and [the task list](ui-layout-tasklist.md). Numeric artwork catalog editing remains an explicitly staged management flow.

Inspector validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (88 Rust-backed browser workflows) and `cargo xtask desktop` passed. New checks cover section applicability/order, tab/scroll/expansion retention, pending text through pane collapse, IME, invalid-field focus/revert and template artwork layout. Visual review: `target/ui/inspector-sheet.png` (960 × 640) and `target/ui/inspector-artwork.png`. Native Windows/Linux interaction remains unverified.

## Atomic sheet inspector completion

- [x] One captured draft stages literal/style/reset/picture changes and completes them through one validated document batch.
- [x] Pending registration protects native close/quit/open/save-as and rejects conflicting bridge mutators; explicit discard restores the original checkpoint state.
- [x] Complete valid fields before selection/editor activation; retain invalid proposals, IME/local undo, pane/palette state and final destination selection through delayed replies.
- [x] Keep exact original targets/revision and advance following commands only to their own completion reply; image import stays protected until resolved.
- [x] Expose captured-context recovery with explicit revert after frontend reload; reconcile lost successful commit replies without replay/implicit undo. Raw typed-field recovery remains a durable workspace follow-up.
- [x] Record required full/UI/desktop verification results.

See [decision 0065](decisions/0065-captured-sheet-inspector-proposals.md). Pending field state is transient and does not introduce a project schema change.

Atomic inspector validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (93 Rust-backed browser workflows) and `cargo xtask desktop` passed. New checks cover bridge lifecycle/bypass guards, atomic failure/undo/checkpoint bytes, invalid navigation repair, delayed original-target/last-selection behaviour, explicit Save from focused fields, interrupted frontend recovery and lost successful commit replies. Browser automation and native builds do not establish native Windows/Linux interaction parity.

## Compact contextual command area

- [x] Shared compact Selection/Insert/Draw/Arrange/context/View groups with stable reserved tracks across sheets/templates and no change to ribbon height.
- [x] Shared quick-access history, contextual Save labels and bounded captured management/arrangement menus for secondary operations.
- [x] Registry-driven action presentation, effective shortcut labels and readable unavailable-state hints; native/control input and one dispatcher remain intact.
- [x] Distinguish open-editor tabs/list from Open project sheet in the explorer, including sheet type and an explicit empty prompt.
- [x] Consolidate shell size tokens and verify narrow command bounds, keyboard menu dismissal/focus and pending text preservation.
- [x] Record full/UI/desktop verification results.

See [decision 0066](decisions/0066-compact-contextual-command-area.md). Action presentation and ribbon definitions are now cohesive modules; broader snapshot/effect/selection ownership extraction remains stage 4 of the task list.

Command-area validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (95 Rust-backed browser workflows) and `cargo xtask desktop` passed. New checks cover stable narrow-width groups/context bounds, explorer sheet opening, common history, pending-field-safe management dialogs, Escape/focus return and effective shortcut/unbound labels. Existing table regressions also verify quick-access Undo/Redo after modal edits. Visual review: `target/ui/commands-sheet.png` and `target/ui/commands-template.png` at 960 × 640. Native Windows/Linux interaction remains unverified.

## Cohesive frontend ownership

- [x] Extract ordered snapshot reconciliation, reply effects, browser input and command palette ownership from the composition root.
- [x] Give sheet selection/inspection and existing tool composition explicit owners, preserving captured revisions, stale-read protection and pending completion.
- [x] Separate template field transactions, navigator projection and captured picture proposals from template selection/interaction coordination.
- [x] Organise working workspace, bridge, shared controls/text/tools and editor adapters; move picture DTOs out of widget ownership.
- [x] Document future-editor integration and the remaining template-controller size/review trigger without speculative editor registrations.

See [decision 0067](decisions/0067-frontend-editor-ownership.md). This source refactor does not change document schemas, action dispatch or bounded session capabilities.

Ownership validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (95 real Rust-backed browser workflows), `cargo xtask desktop` and frontend formatting passed. Existing workflows verify delayed original-target completion, invalid input/IME, inspector reload recovery, picture publication/reopen, history and retained tabs. An initial interrupted browser run reported picture failures; an instrumented full run and the final standard UI gate each passed all 95 workflows. Native Windows/Linux interaction remains unverified.

## Saved library templates in Add sheet

- [x] New-sheet drafts list project-bundled and saved local-library templates without requiring the template editor's manual import action.
- [x] Capture the complete selected body in a revision-guarded sheet preview; atomically import/create on Apply with exact one-step undo/redo, including a fresh source view.
- [x] Preserve project state on browsing, invalid previews and cancellation; commit the reviewed body independently of later library availability.
- [x] Add bridge and browser regressions for saved-template selection through the Project explorer and offline project persistence.

See [decision 0068](decisions/0068-library-templates-in-sheet-creation.md). Richer chooser presentation, project-default integration and reviewed adoption remain in the template editor plan.

Add-sheet library validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (96 Rust-backed browser workflows) and `cargo xtask desktop` passed. The new regression covers direct explorer selection without manual import, cancellation, exact combined undo/redo and saved project contents. Bridge coverage also checks invalid preview, cancelled-token rejection, captured-body commit after source removal and offline reopen. Native Windows/Linux interaction remains unverified.

## Explorer sheet drag ordering

- [x] Above/below sheet drops with an insertion marker, scoped to the existing owning document and distinct from open-tab order.
- [x] Capture project context/revision and dispatch the existing sheet Move operation; preserve numbers, identities, source geometry, placement and active editor.
- [x] Preserve redo on no-op/cancelled/outside/cross-document drops; clear transient drag state on snapshot/mode changes and retain explorer focus/expansion.
- [x] Block drag operations during pending inspector input, composition, active tools and busy operations; keep the existing Move up/Move down alternative.
- [x] Browser regressions cover real pointer drags in both directions, second-document offsets, boundaries, cancellation, save/reload and exact undo/redo, plus pending-inspector protection.

No persistence, core command or action-registry changes are needed. Moving sheets between documents remains an explicit ownership operation rather than an explorer ordering gesture.

Explorer ordering validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (98 Rust-backed browser workflows) and `cargo xtask desktop` passed. Real Chromium drags cover before/after positions, nonzero document offsets, saved membership and unchanged sheet contents/active editor; cancellation and pending-input checks exercise the actual Rust-backed workspace. Native Windows/Linux drag interaction remains unverified.

Native drop correction: the reported plus cursor/no reorder came from enabled native file-drop interception, which accepts macOS drops as Copy before the HTML handler. The editor window now disables it. A native test reads the same generated context used to construct the real host; it failed against the old setting and passes with interception disabled. `cargo xtask desktop` now runs native-host tests as well as formatting/Clippy. This is configuration regression coverage, not automated native dragging. The setting requires a full desktop rebuild/restart rather than a frontend refresh.

Correction validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (98 workflows), `cargo xtask desktop` (including the native configuration regression), and an offline `npm run desktop:build -- --debug` passed. The rebuilt executable is under `apps/desktop/src-tauri/target/debug`. Actual native pointer dragging was not automated or claimed; browser workflows continue to verify order/history against real Rust state.

## New project — electrical authoring slice 1

- [x] Pure application baseline construction with explicit fresh project/sheet/view identities and no fixture equipment; apply the existing adapter's saved-template bundling policy before desktop exposure.
- [x] Register unbound New project through the shared registry/dispatcher, File ribbon and command search; review without changing the current document.
- [x] Capture the original revision through Create, Save and create, Discard and create and Cancel. Reject stale confirmations and require explicit permission before discarding unsaved project edits.
- [x] Require retained template editors to close through their own save/discard lifecycle, and preserve pending inspector fields and unfinished tools even when discard is requested.
- [x] Install a fully validated candidate as a fresh unsaved session, clear old transient previews/selection/report state, and activate its one schematic sheet without carrying over previous project undo.
- [x] Require explicit first Save as, retain unsaved state through failed saves, preserve old files, and round-trip complete saved-template bodies without library publication or a new project schema.
- [x] Add bridge regressions for empty baseline/counts, fresh IDs, stale contexts, explicit discard, retained templates/inspector/tools, failed Save as and portable reopen; add browser review/cancel/save/discard/stale-response and first-sheet editing/history workflows.

See the [authoring task list](electrical-authoring-plan.md) and [decision 0069](decisions/0069-first-electrical-authoring-workflow.md). Symbol/device placement and electrical connection/export UI remain pending. Startup still uses the demonstration; File → New is the explicit empty-project path.

Verification also exposed a pre-existing asynchronous picture-test race: reopening a saved JPEG/SVG template could check a PNG still visible from the previously opened catalogue entry. The browser regression now waits for the requested template name before checking its exact saved image bytes. No picture model or persistence behavior was changed.

New-project validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (101 real Rust-backed browser workflows), `cargo xtask desktop` and offline `npm run desktop:build -- --debug` passed. Four dedicated bridge regressions cover creation/history/lifecycle/save failures, and three browser workflows cover real review/cancel/save/discard/stale replies and editable first-sheet geometry. The action inventory is now 64, with New explicitly unbound. Visual review: `target/ui/new-project.png`, `new-project-review.png` and `new-project-dirty-review.png`. Actual native New/Save as chooser interaction and Windows/Linux execution remain separate manual/platform acceptance work; browser tests verify the unavailable-chooser failure path and Rust tests verify first-save/reopen behavior.

## Saved symbols and owned-pin mappings — electrical authoring slice 2

- [x] Distinct typed symbol definition/revision/local-pin/representation identities and a generic saved two-pin body built with shared checked primitive/path geometry.
- [x] Complete explicit device-terminal mappings, view/origin/style validation, fresh owned anchors and a reconstructed ownership index; repeated symbols remain views of existing equipment.
- [x] Guard generic owned-pin edits, drawing replacement, in-use body/style/representation deletion and drawing-bearing electrical subsystem publication.
- [x] Simultaneous group movement through the existing route geometry engine, exact local symbol/anchor/route restoration, coherent batch rollback and no-op/checkpoint preservation.
- [x] Strict project-v17 symbol bundle and separate persistence DTOs with offline bodies, validated encoded anchors and preserved older canonical formats when symbols are absent.
- [x] Ten dedicated adapter/application regressions cover mappings, immutable bodies, ownership failures, repeated equipment counts, connected geometry, history, persistence corruption and legacy preservation.

See [decision 0070](decisions/0070-symbol-definitions-and-owned-pins.md) and the [authoring task list](electrical-authoring-plan.md). This is a headless foundation; symbol rendering, placement actions, bridge targets, inspector support and the custom symbol editor remain subsequent UI work. Existing browser checks demonstrate regression compatibility, not new symbol interaction.

Symbol-foundation validation (macOS/aarch64): all ten dedicated symbol regressions, `cargo xtask full`, `cargo xtask ui` (101 existing Rust-backed browser workflows) and `cargo xtask desktop` passed. Persistence tests include strict v17/embedded-v1 headers, malformed/duplicate/foreign mappings, exact anchor reconstruction, explicit text override intent, offline real-file reopen, unchanged physical report counts and legacy canonical preservation. Native symbol interaction is not implemented or claimed; Windows/Linux execution remains unverified.


## Visible device representations — electrical authoring slice 3, first increment

- [x] Drawing ribbon and command-search actions for generic two-pin devices and additional representations of existing two-terminal equipment. Exact view-coordinate placement uses shared unit controls and a captured registry/dispatcher transaction.
- [x] Real symbol body rendering, live device designation and terminal numbers, independent representation selection and real pin hit targets.
- [x] Shared text/font/alignment controls and normal appearance inheritance, with separate text/stroke colours and exact property undo. Designation edits retain real electrical ownership.
- [x] Existing Move/drag previews include the body, owned pins and touching routes; shared mixed-group layout deduplicates pins and adjusts routes in one pass, preserving exact Undo/Redo. Independent pin movement and unsupported symbol rotate/mirror are disabled.
- [x] Offline v17 save/reopen retains bundled bodies, explicit mappings and real equipment counts; an additional representation creates no physical equipment.
- [ ] Queued pointer/snap placement, delayed final-click and identity-allocation failure injection complete the remaining slice-3 placement gate.
- [ ] Actual native placement/drag/chooser interaction and Windows/Linux execution.

See [decision 0071](decisions/0071-visible-device-representations.md) for ownership and extension boundaries. The action inventory is 66; both placement actions are deliberately unbound. Custom symbol editing and new conductor creation remain subsequent work.

Visible-symbol validation (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (102 real Rust-backed browser workflows), `cargo xtask desktop` and offline `npm run desktop:build -- --debug` passed. Four dedicated bridge regressions cover placement, repeated representations, strict failures, live properties, offline reopen, owned-pin previews and lifecycle guards; eleven adapter symbol regressions include mixed symbol/standalone-anchor routing with exact history. After visual review, the focused browser workflow also passed direct body drag, numeric Move, exact Undo/Redo, independent text formatting, shared designation, disabled rotate/mirror and saved reopen. Final frontend formatting/build checks passed. Visual review: `target/ui/symbol-placement.png`. The macOS debug executable was rebuilt; this does not claim actual native placement/IME/chooser interaction or Windows/Linux acceptance.


## Pointer placement and custom symbol editor — continued symbol authoring

- [x] Shared annotation/symbol placement interaction with exact unit fields, retained identities, common Rust snap resolution, cycling/suppression, cancellation and a final-click coordinate queued before draining previews.
- [x] Shared application placement preflight; no equipment/body imports/history during previews; commit consumes the latest valid captured proposal as one transaction.
- [x] Real symbol tab/pane surface with its own draft revision, exact Undo/Redo, common primitive geometry/gestures and local pin/whole-path inspection. Shared surface activation has one owner.
- [x] Checked compound fields and closed primitive preview tokens; pending fields/gestures protect navigation and lifecycle operations.
- [x] Immutable body publication into the owning project; explicit body choice for future placements, offline v17 persistence and no automatic changes to placed symbols. Project publication Undo/Redo reconciles the retained draft checkpoint.
- [x] Variable pin add/remove/label/position edits, captured local selection and explicit complete new/existing terminal bindings, including swapped mappings without new equipment.
- [x] Direct editing of existing geometry: stroke-scoped canvas selection, whole-path and independent pin dragging, vertex handles, exact closed-path edits and shared drag/preview/undo behavior.
- [x] Explicit Place symbol command in Drawing and Library, saved-body selection with shared visual preview, remembered valid choice and pointer placement as the chooser's Enter action.
- [ ] Multipart/subset terminal mapping. Explicit selected-sheet revision adoption, text artwork and external symbol-library storage are implemented in the later slices below.
- [ ] Injectable per-placement entropy-failure coverage and actual native placement/IME/chooser acceptance on supported hosts.

See [decision 0072](decisions/0072-symbol-placement-and-definition-editor.md). The current action inventory is 76. New symbol operations remain deliberately unbound. Save in the symbol tab bundles a revision in the project; saving that project to disk remains a separate lifecycle operation.

Custom-symbol validation (2026-11-11, macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (105 real Rust-backed browser workflows), `cargo xtask desktop` and offline `npm run desktop:build -- --debug` passed. Six dedicated symbol-editor bridge tests and two pointer-placement tests cover independent draft history, guarded lifecycle, immutable publication/checkpoint reconciliation, closed preview tokens, variable pin edits, complete explicit bindings and offline reopen. Browser coverage includes delayed final clicks, cancellation, compound pin coordinates, shared primitives, swapped terminal mappings, rejected duplicate bindings and saved bodies. The complete run also verifies adding the first sheet after an empty project; inactive symbol updates no longer re-enter workspace reconciliation. Visual review: `target/ui/custom-symbol-editor.png`, `variable-pin-symbol.png` and `symbol-pin-mapping.png`. The macOS debug executable was rebuilt. Actual native placement/IME/chooser interaction and Windows/Linux execution remain unverified; per-placement entropy-failure injection remains the separate unchecked gate above.

Existing-geometry editing correction (2026-11-11, macOS/aarch64): pins and graphical paths now support independent canvas selection/dragging, selected paths expose vertex handles, and empty canvas clears selection. Wider stroke hit targets exclude filled interiors/bounding rectangles. The shared drag tool retains the final release coordinate and queues validated pin/path previews; closed paths keep their first/last vertex together. A dedicated bridge regression covers captured-target validation, transient candidate geometry, invalidated/replayed/stale tokens and exact history. The new browser workflow covers near-stroke selection, immediate dragging with delayed protection/preview replies, Fit and handle size, independent pin movement, Escape, exact Undo/Redo and saved-project reopen. `cargo xtask full`, final `cargo xtask ui` (106 workflows), final `cargo xtask desktop` and offline debug app rebuild passed. Actual native pointer interaction remains manual acceptance work.

Saved-symbol placement discoverability (2026-11-11, macOS/aarch64): Drawing → Electrical → Symbol, Library → Place symbol and command search now open the same chooser. Saved/generic bodies have a read-only visual preview using the shared body/pin/text renderers; saved bodies precede the generic fallback, a valid previous choice is remembered, and Enter starts the existing pointer tool. Numeric placement and existing-device representation mappings retain their explicit alternatives. The action inventory remains 76 and persistence is unchanged. `cargo xtask full`, `cargo xtask ui` (107 real Rust-backed workflows), `cargo xtask desktop` and offline debug app rebuild passed. The added workflow creates/saves a three-pin body, opens it from Drawing and Library, switches previews, cancels without edits, and places the exact selected revision/mapping on the sheet. Existing custom-body coverage also checks that the default preview contains the saved additional path. Visual review: `target/ui/place-saved-symbol.png`. Actual native pointer interaction and other-platform execution remain unverified.

## Sheet deletion and terminal connections

- [x] Register drawing-only Delete through Drawing/Edit/palette and Delete/Backspace with canvas focus; query real captured-selection eligibility and preserve text/IME/repeat protection.
- [x] Delete graphics, whole routes, standalone anchors and complete symbol representations in one validated batch, deduplicating owned pins/touching routes and preserving electrical equipment/conductors, other views and immutable bodies. Exact undo restores all drawing geometry and ownership indexes.
- [x] Expose the new unbound Connect terminals action as Wire beside Symbol; keep the W/existing-conductor action identity unchanged.
- [x] Retain source/destination pin IDs, fallible new identities, accepted bend coordinates/orientation and snapping modifiers; share preview queue/path keys/Rust snap resolution and consume only the latest closed valid proposal.
- [x] Create conductor plus route atomically, reject free-end/same-terminal/invalid/superseded proposals, and protect unfinished connections through native dirty/revision, tab, New/Open and Save as guards.
- [x] Require explicit existing/parallel connection choices; preserve electrical A/B identity and select already-routed matches without a duplicate, project edit or history/checkpoint change.
- [x] Reuse route creation appearance/scene projection and existing connected-symbol movement with exact history. Preview routes ignore pointer hits so they cannot cover destination pins after hover settles.
- [ ] Separate conductor-first W host UI, route vertex editing, electrical reconnect/deletion review, draft diagnostics and wire-list export remain later authoring gates.
- [ ] Actual native pointer/IME/chooser acceptance and Windows/Linux execution.

See [decision 0073](decisions/0073-sheet-deletion-and-terminal-connections.md). The current action inventory is 78; no persistence schema change is required. Three new adapter/application tests cover connection planning/history, reversed existing-route identity, drawing-only mixed deletion and offline persistence. Three bridge regressions cover retained/superseded tokens, native lifecycle guards, explicit existing/parallel choices, cancellation, protected Delete keys, exact history and saved real electrical endpoints. Two new browser workflows cover rapid clicks with delayed validation and latched Alt state, bend acceptance, exact connected movement/undo, explicit existing-route selection, cancellation/redo, Delete/Backspace/text protection, connected-symbol removal, graphical line deletion and saved reopen. A hover regression first reproduced a preview route intercepting the destination pin; it passes with scoped preview hit testing disabled.

Validation (2026-11-11, macOS/aarch64): `cargo xtask full`, final `cargo xtask ui` (109 real Rust-backed browser workflows), final `cargo xtask desktop` and offline `npm run desktop:build -- --debug` passed. Visual review: `target/ui/connected-symbols.png`. The macOS debug executable was rebuilt; actual native interaction remains distinct from these browser/build checks.

Connector snap/feedback follow-up (2026-11-11, macOS/aarch64): Wire now attracts nearby eligible real pins using the shared deterministic terminal-only query, the sheet marker radius plus ten screen pixels, captured view/revision and exclusion of every representation of the selected source terminal. A pulsing green halo identifies the unique target for source/destination selection; reduced-motion settings use a steady highlight. Feedback ignores pointer hits and clears when moving away/cancelling. A click resolves its own captured position/modifier before accepting a real anchor ID; neither stale hover replies nor grid/path coincidences can supply the electrical target. Two added bridge regressions cover inclusive/outside radii, suppression, hover without edits, token invalidation on leaving a target, and same-terminal representation exclusions. The added browser workflow covers near-source/destination clicks, unique green feedback, delayed hover races, leaving the radius, source exclusion, zoom and reduced motion, exact committed endpoints and cleanup. Existing wire movement, deletion, cancellation and history workflows also pass.

Connector validation: `cargo xtask full`, `cargo xtask ui` (110 real Rust-backed workflows), `cargo xtask desktop` and offline debug app rebuild passed. Visual review: `target/ui/wire-connector-snap.png`. The current action inventory remains 78 and persistence is unchanged. The debug app was rebuilt; actual native pointer/IME interaction and Windows/Linux execution remain unverified.


## Direct wire segment editing

- [x] Drag straight wires perpendicular to insert two elbows with fixed connector endpoints.
- [x] Drag terminal legs sideways to create new connector stubs; retain conductor/anchor/view/appearance identity.
- [x] Reuse existing domain segment geometry and route replacement with revision-bound closed previews and exact undo/redo.
- [x] Register Edit wire path with exact numeric segment choice; retain final pointer release and grab offset through delayed previews.
- [x] Reject invalid/superseded proposals; include edits in lifecycle guards; cancellation and no-op preserve history.

See [decision 0074](decisions/0074-direct-wire-segment-editing.md). Two application tests cover inclusive nearest-segment picking, stable elbow ties, full integer spans and invalid/free geometry. Two bridge regressions cover both terminal legs, exact history, unchanged electrical objects, no-op redo, saved reopen, invalid/overflow input and superseded tokens. A real Rust-backed browser workflow covers direct dragging, delayed final previews, exact undo/redo, Escape and numeric editing. The drawing-list test helper now waits for its own committed sheet identity instead of a repeated status message, and derives overflow from its actual starting fixture so it also runs independently. Action inventory: 79. No persistence migration. Verification: `cargo xtask full`, `cargo xtask ui` (111 real Rust-backed browser workflows), `cargo xtask desktop` and the debug desktop rebuild passed on macOS/aarch64. Visual review: `target/ui/wire-segment-drag.png`. Actual native pointer/IME interaction and Windows/Linux execution remain unverified.


## Visible drawing grid and snap preferences

- [x] Bottom-right visibility toggle with 500 ms long-press settings, right-click and keyboard/menu/search alternatives.
- [x] Shared workspace preference source for dots/lines, exact positive spacing, independent visibility and snap enablement; persist locally without project/history changes.
- [x] Drawing-origin overlay stays aligned through zoom and sheet placement; thin dense display grids without changing snap spacing or intercepting selection.
- [x] Configure shared Rust snap queries for sheet placement/movement, primitives, paths, intermediate wire bends and perpendicular wire-segment drags. Preserve numeric/Alt bypass, other snap priorities, real-pin attachment and closed-proposal commits.
- [x] Template/symbol definition editor grid integration through shared context, renderer and pointer policies.
- [ ] Configurable origins and per-view profiles.

See [decision 0075](decisions/0075-visible-drawing-grid.md). Action inventory: 81. Two bridge tests cover registered preference actions, shared placement/movement spacing, disabled/suppressed/exact input, invalidation and unchanged project history. A route regression covers perpendicular grid snapping with fixed pins. Two browser workflows cover visibility, cancelled/accepted long press, keyboard settings, invalid spacing, local persistence, zoom, configured snapping while hidden, disabled snapping and Alt bypass for primitives.

Verification (macOS/aarch64): `cargo xtask full`, final `cargo xtask ui` (113 real Rust-backed workflows), final `cargo xtask desktop` and debug desktop rebuild passed. Visual review: `target/ui/drawing-grid.png`. Actual native pointer/IME interaction and Windows/Linux execution remain unverified.


## Shared visual-editor grid contexts

- [x] Require grid contexts on registered editor surfaces; restore independent footer state and local settings on activation.
- [x] Reuse one preference store, footer control and SVG renderer across sheet, template and symbol editors, preserving existing sheet settings.
- [x] Share headless integer snapping for definition artwork, primitives, paths, pin/vertex/whole-path movement and template table movement/outer-edge resizing. Preserve margin priority, numeric/Alt bypass, checked translation and closed proposals.
- [x] Repaint overlays without resetting live previews; exclude grids from Fit and hit testing.

See [decision 0076](decisions/0076-shared-editor-grid-contexts.md). Definition editors default to a visible 1 mm grid with optional snapping initially off. The action inventory remains 81; persistence is unchanged. Three shared preview tests cover point policies, exact/Alt input, rigid translation, text extents, invalid plans and checked overflow. Bridge regressions cover definition-grid actions, closed snapped proposals, exact histories, token invalidation and table margin priority. The new cross-editor browser workflow verifies independent settings, tab restoration, real snapped primitives and undo/redo while preserving project state; existing manipulation workflows also pass.

Verification (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (114 real Rust-backed workflows), `cargo xtask desktop` and debug desktop rebuild passed. Visual review: `target/ui/shared-editor-grid.png`. Actual native pointer/IME interaction and Windows/Linux execution remain unverified.


## Planned symbol library and editor completion

The user requested a two-level workflow: a detached searchable library browser with tree/list/thumbnail selection and symbol management, plus editing in the main workspace. The [completion plan](symbol-library-and-editor-plan.md) records the agreed window split, existing foundation, storage/removal/revision boundaries, ordered tasks and acceptance gates. The initial design pass established this sequence; catalogue storage and the in-app browser are now implemented below. Subsequent sections record detached browsing and retained symbol sessions; remaining editor tools continue below.


## Symbol catalogue and category/definition/revision browser

- [x] Headless category, metadata, immutable numbered revision, recommendation and Removed/Restore contracts.
- [x] Strict standalone schema, shared symbol body DTO conversion, golden fixture, observed-version publisher and cooperating-writer file adapter.
- [x] Searchable tree with revision leaves, list results and shared exact-body preview; distinct built-in, library, project and removed sources.
- [x] Central New/Edit/Duplicate/metadata/category/recommend/remove/restore/import/publish/place operations; main-editor handoff and exact body placement through the existing project transaction.
- [x] Independent library publication/checkpoints, dirty-draft replacement guards, pending-field native protection and interrupted-field recovery.
- [x] Detached native library window (follow-up below).
- [x] Multiple retained symbol drafts (follow-up below).
- [ ] Thumbnails, richer editor artwork and explicit consuming-project revision adoption.

See [decision 0077](decisions/0077-symbol-catalogue-and-revision-tree.md). Action inventory: 95. Project persistence is unchanged; external library schema is v1. Adapter regressions cover category cycles/conflicts, authored ordering, strict canonical round trips, immutable history, stale writers, retained locks, removal and failed reload. Bridge regressions cover publication/history isolation, exact old-revision placement/offline reopen, duplication, failed/stale writes and pending-field lifecycle. The browser workflow covers categories, search, revision recommendation/removal/restore, exact editor selection, metadata retention when publishing another revision and selected-revision placement. Verification (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (115 real Rust-backed browser workflows), `cargo xtask desktop` and the debug desktop rebuild passed. Visual review: `target/ui/symbol-library-revisions.png`. Actual native multi-window/pointer/IME testing and Windows/Linux execution remain unverified.


## Detached symbol-library shell

- [x] Separate native browser entry over the existing tree/list/preview, with one shared document controller and browser fallback.
- [x] Authenticated window roles, per-page connection/replay guards, global host inputs, ordered replies and captured Edit/Place routing.
- [x] Revisioned refresh notifications without query loops; preserve pending fields/search/selection and publication targets across refresh.
- [x] Reuse/focus the library window; protect library fields independently from unrelated main drafts; guard application close/quit.
- [x] Restore native bounds within available display work areas, including window frames; keep preferences outside document data.
- [x] Add headless role/input/destination regressions, native bounds tests and a repeatable isolated real-webview smoke runner.

See [decision 0078](decisions/0078-detached-symbol-library-window.md). Action inventory remains 95 and persistence schemas are unchanged. Verification (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (115 real Rust-backed browser workflows), `cargo xtask desktop`, the debug desktop rebuild and `npm run test:native-library` passed. The native runner exercises actual Tauri webviews, including catalogue save/refresh, window bounds/reuse/close, dirty draft protection, Edit/Place handoffs, cancelled placement and clean application exit; its log is `target/native-symbol-library-smoke.log`. Physical pointer/IME/accessibility checks and Windows/Linux execution remain unverified. Retained symbol drafts are implemented below; richer editor tools, thumbnails and explicit revision adoption remain later stages.


## Retained symbol sessions and direct pin tools

- [x] Retain several project/library symbol drafts with separate exact histories, checkpoints and opening bases; reactivate an already-open revision.
- [x] Project every symbol tab into the common strip; retain selection/view boxes and protect invalid raw fields and active tools on switches.
- [x] Save/close an inactive tab to its owning project/library; preserve other drafts and all histories on failures; include inactive drafts in native dirty/revision guards.
- [x] Reconcile hidden project-publication checkpoints through project Undo/Redo without erasing local Undo/Redo.
- [x] Add repeated local-pin pointer placement with shared grid proposals, final-release semantics, fresh IDs, unique labels and exact undo.
- [x] Add a noninteractive origin overlay, registered local pin/path duplication and Delete/Backspace with safe selection reconciliation.
- [ ] Multi-selection/arrange, stable artwork IDs, path/text/ellipse content, pin facing/lead presentation, unfinished drafts and richer validation.

See [decision 0079](decisions/0079-retained-symbol-sessions-and-pin-placement.md). Action inventory: 97. Project v17 and symbol-library v1 are unchanged. Four bridge tests cover session isolation/checkpoints/exact revisions/failures; a draft regression covers exact duplication and overflow. Two browser workflows cover real tabs, owner-aware close, invalid fields, snapped pin placement and Delete/Undo. The native smoke now checks retained inactive drafts. Verification (macOS/aarch64): `cargo xtask full`, final `cargo xtask ui` (117 real Rust-backed browser workflows), final `cargo xtask desktop`, debug desktop rebuild and the updated `npm run test:native-library` all passed. Visual review: `target/ui/symbol-sessions.png`; native report: `target/native-symbol-library-smoke.log`. The native smoke exercises multiple retained drafts and the inactive-draft quit guard as well as the two-window library workflow. Physical pointer/IME/accessibility checks and Windows/Linux execution remain unverified.

## Identified symbol artwork, mixed groups and pin presentation

- [x] Stable artwork identities and ordered path/ellipse/literal-text shapes, with shared base text attributes and no separate caption fields.
- [x] Shared drawing/text controls and renderers across symbol editing, library previews and placed sheet symbols; preview fitting includes measured glyphs and pin leads.
- [x] Shift-click canvas/explorer mixed selection, whole-group movement, exact arrangement offsets/pivots, rotation/mirroring, origin alignment/distribution, duplication and Delete with coherent history.
- [x] Retain artwork identity after earlier objects are removed; allocate fresh duplicate IDs while preserving relative artwork paint order and unique pin labels.
- [x] Explicit pin-facing direction/lead length without changing electrical connection points or terminal mappings; checked transforms/placement preserve presentation and exact undo.
- [x] Separate strict rich-artwork DTOs: project v18/nested symbol v2 and standalone symbol-library v2 only when needed; old v17/library-v1 bodies remain readable and canonically unchanged.
- [x] Model/adapter/bridge regressions for exact mixed edits, overflow, immutable publication, strict golden records, literal multilingual text/explicit false attributes, stale proposals and explorer focus during property completion.
- [x] Unfinished/blank drafts and navigable publication validation (implemented below).

See [decision 0080](decisions/0080-identified-symbol-artwork-and-group-editing.md). Action inventory: 101. Existing valid generic New and minimum-content requirements remain. The rich-artwork browser workflow covers creation, shared text attributes, pin presentation, mixed arrangement, undo and duplication. Verification (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (118 real Rust-backed browser workflows), `cargo xtask desktop`, final workspace Clippy, the debug desktop rebuild and `npm run test:native-library` passed. The updated native smoke exercises pin-facing/lead fields in the actual webview as well as retained sessions and detached-window handoffs. Visual review: `target/ui/symbol-artwork.png`; native report: `target/native-symbol-library-smoke.log`. Physical pointer/IME/accessibility checks and Windows/Linux execution remain unverified.


## Blank symbol drafts and navigable publication validation

- [x] Separate structurally valid editable content from strict immutable symbol revisions, with no persistence-schema change or implicit draft-to-project conversion.
- [x] Genuine blank New in workspace/library, deletion of final objects, unfinished names and blank/duplicate pin labels, exact local history and checkpoint reconciliation.
- [x] Deterministic full publication diagnostics with stable pin targets; inspector navigation, Validate action and shared registry Save eligibility.
- [x] Independently reject incomplete project/library publication while preserving drafts/history and without creating a library file.
- [x] Cover blank-to-complete authoring, exact group deletion/undo, structural rollback, retained sessions, raw-field recovery and real library save in regression workflows.

See [decision 0081](decisions/0081-unfinished-symbol-content-and-validation.md). Action inventory: 102. Unfinished drafts remain session-local and protected by existing lifecycle guards; persistent draft files/restart recovery remain unimplemented. Thumbnail browsing and explicit revision adoption are subsequent stages. Verification (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (119 real Rust-backed browser workflows), `cargo xtask desktop`, the final debug desktop rebuild and `npm run test:native-library` passed. A final focused browser regression additionally verifies Validate restores keyboard focus after dispatch and expands a collapsed issue section; the native smoke verifies that focus in the actual webview too. The full run also covers whitespace-only pin labels and navigation into a collapsed target section. Visual review: `target/ui/symbol-readiness.png`; native report: `target/native-symbol-library-smoke.log`. Physical pointer/IME/accessibility checks and Windows/Linux execution remain unverified.


## Save as new symbol and shared thumbnail results

- [x] Explicit captured Save as new review with name/destination, fresh identities, validated project/library publication and source/session/history preservation.
- [x] Share application copying with library Duplicate; preserve ordered paths/ellipse/text, base attributes and pin presentation without changing consuming occurrences.
- [x] Guard stale/unreviewed submissions and failed/stale writers; install the copy only after success and reconcile project-publication checkpoints through undo/redo.
- [x] Share exact revision/query/selection between list and thumbnail results, pending-field guards, keyboard editing, empty states, mode preference and per-mode scroll.
- [x] Shared measured vector previews, 128-entry revision cache, at most four mounts/frame, near-viewport prefetch and offscreen SVG release.
- [x] Deterministic 320-definition/640-revision browser workload with deep categories, historical artwork and long names; local probe artifact and native smoke coverage.

See decisions [0082](decisions/0082-save-symbol-drafts-as-new-definitions.md) and [0083](decisions/0083-shared-symbol-results-and-bounded-thumbnails.md). Action inventory: 103. Published schemas are unchanged; source drafts retain their existing session-only persistence limits. Custom split-width preferences, restart selection restoration and explicit revision adoption remain subsequent work. Verification (macOS/aarch64): `cargo xtask full`, final `cargo xtask ui` (121 real Rust-backed browser workflows), `cargo xtask desktop`, final application/bridge Clippy, the debug desktop rebuild and `npm run test:native-library` passed. Native smoke exercises an actual library copy, clean-copy close/source-tab restoration, thumbnail mounting and the existing window/session guards. A delayed-command-reply regression now makes fixture setup wait for rendered/unlocked fields before typing. Visuals: `target/ui/symbol-save-as-new.png`, `target/ui/symbol-library-thumbnails.png`; bounded workload: `target/ui/symbol-library-probe.json`; native report: `target/native-symbol-library-smoke.log`. Physical pointer/IME/accessibility checks and Windows/Linux execution remain unverified.


## Explicit saved symbol revision adoption

- [x] Registered selection-dependent Review symbol revision action with exact target choices, current/target artwork, pin changes and connected-route previews.
- [x] Complete explicit real-terminal mappings, surviving pin-ID defaults and incompatibility diagnostics; reject incomplete/duplicate/foreign mappings, count differences, overflow and invalid routing coherently.
- [x] Preserve real devices, terminals, conductors and terminal-owned anchor identities; update selected same-definition occurrences on one sheet only, moving deduplicated shared routes once.
- [x] Closed captured proposals and original action contexts, invalid-preview token invalidation, explicit cancellation and native pending-operation guards.
- [x] Atomic body import/adoption, exact geometry and mapping undo/redo, saved checkpoints, immutable captured recommendations and offline project reopen with bundled bodies.

See [decision 0084](decisions/0084-explicit-symbol-revision-adoption.md), [model regressions](../crates/ecad-adapters/tests/symbols/adoption.rs), [bridge workflows](../crates/ecad-bridge/tests/symbol_adoption.rs) and [browser workflow](../apps/desktop/tests/symbol-adoption.mjs). Action inventory: 104. No persistence schema change. Project-wide usage selection and multipart/subset/device-topology changes remain future work. Verification (macOS/aarch64): `cargo xtask full`, final `cargo xtask ui` (122 real Rust-backed browser workflows), `cargo xtask desktop`, the final debug desktop rebuild and `npm run test:native-library` passed. The review command uses Drawing → More… and the command palette, preserving the existing narrow ribbon and shared editor dimensions. Native smoke starts from a saved temporary project, opens/renders/cancels the review without advancing the revision, then verifies exact placement undo and clean exit. It drives DOM events in actual Tauri/WKWebView windows; physical pointer/IME/accessibility checks and Windows/Linux execution remain unverified. Visual review: `target/ui/symbol-revision-review.png`; native report: `target/native-symbol-library-smoke.log`.


## Symbol library visibility and entry points

- [x] Give the detached library an explicit flex root that overrides the main workspace grid; retain full-height tree, list/thumbnail results and details with visible error feedback.
- [x] Expose one Symbols browser entry on the Library ribbon; keep drawing placement on Drawing and revision management/editor selection in the library.
- [x] Right-click a placed symbol to edit its captured exact saved revision through the existing registered dispatcher; cancellation and opening the editor leave project history and placements unchanged.
- [x] Select list entries across their rows and retain keyboard activation on result buttons.
- [x] Add detached viewport-bounds regressions and an exact two-definition context-edit workflow; extend actual native smoke with visible catalogue bounds and context-menu editing.

Verification (macOS/aarch64): `cargo xtask full`, `cargo xtask ui` (124 real Rust-backed browser workflows), `cargo xtask desktop`, the final debug rebuild and `npm run test:native-library` passed. Browser regressions verify detached tree/result/thumbnail bounds at full and narrow sizes, the single ribbon entry, library-selected editing and context editing against a different selected definition. Native WKWebView smoke verifies visible catalogue/result bounds, waits for context-menu readiness, edits the placed body’s exact revision, and retains the existing adoption/cancellation/history checks. Visual: `target/ui/detached-symbol-library.png`; native log: `target/native-symbol-library-smoke.log`. Physical pointer/IME/accessibility and Windows/Linux execution remain unverified. Action inventory remains 104; persistence and adoption semantics are unchanged.


## Symbol grid snapping, connector markers and movable identifiers

- [x] Default symbol grid/snapping to 1 mm/on, retain explicit saved preferences, and expose shared settings from the Symbol ribbon and footer. Numeric input and Alt retain exact/bypass semantics.
- [x] Add Circle/Square/Triangle/Pill pin presentation with facing-oriented markers shared by editor, catalogue/placement previews, thumbnails, paper, sheet and adoption projections.
- [x] Edit identifier-relative X/Y numerically or drag its text with grid snapping and closed previews; preserve pin/terminal identities and connection coordinates, exact undo/redo and checked transform/overflow behavior.
- [x] Persist new appearance content in project v19 / nested symbols v3 and library v3; retain canonical earlier fixtures and reject downgrade envelopes without dropping fields.
- [x] Add model, persistence, bridge and browser regressions for all styles, snapped/Alt edits, delayed label dragging, exact history, saved placement and offline reopening; extend native smoke with presentation and symbol-grid controls.

See [decision 0085](decisions/0085-symbol-connector-graphics-and-identifier-placement.md). Verification (macOS/aarch64): `cargo xtask full`, final `cargo xtask ui` (125 real Rust-backed browser workflows), `cargo xtask desktop`, the final debug desktop rebuild and `npm run test:native-library` passed. The new browser workflow verifies default symbol snapping, grid spacing, Alt bypass, every marker, delayed identifier dragging, exact undo/redo, unchanged pin coordinates, saved sheet rendering, offline reopening and library-v3 publication. Core checks cover exact history/transforms/overflow and strict old-envelope rejection while preserving v1/v2 golden bytes. Native smoke verifies marker/identifier controls and that grid settings target the symbol editor. A delayed reload fixture now waits for workspace readiness, and symbol context menus consume their event instead of also dispatching Properties. Visual: `target/ui/symbol-connectors.png`; native log: `target/native-symbol-library-smoke.log`. Physical pointer/IME/accessibility checks and Windows/Linux execution remain unverified. Action inventory remains 104.
