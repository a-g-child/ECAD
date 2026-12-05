# Architecture

A modular desktop application with a headless Rust editing engine. The bounded Tauri host and SVG frontend are implemented; they do not own authoritative electrical state. See the [capability checklist](implementation-checklist.md) for delivery limits and [roadmap](roadmap.md) for extensions.

## Principles

Keep difficult-to-reverse choices explicit: identity, topology, ownership, commands, units, inheritance and persistence versions. Put replaceable technologies behind narrow boundaries: desktop host, renderer, file encoding, Git implementation, indexes and exchange libraries. Add modules for working consumers rather than a speculative plugin framework.

## Dependency direction

```mermaid
flowchart TD
    UI[TypeScript workspace and tools] --> BRIDGE[Typed desktop bridge]
    BRIDGE --> APP[Application commands and queries]
    APP --> DOMAIN[Domain model and rules]
    ADAPTERS[Storage and service adapters] --> APP
    ADAPTERS --> DOMAIN
    HOST[Tauri composition root] --> BRIDGE
    HOST --> ADAPTERS
```

Arrows indicate source dependencies. The domain has no dependencies; the application depends only on the domain and defines its IO contracts. The host constructs concrete adapters. The standalone native Cargo project keeps core checks independent of platform webview libraries.

| Area | Owns | Excludes |
| --- | --- | --- |
| Domain | Typed identities/units, electrical topology, hierarchy, representations, structured geometry, styles and invariant checks | Filesystem, widgets, Tauri and Git |
| Application | Sessions, commands, transactions/history, revision guards, previews, properties and service contracts | Concrete storage or frontend components |
| Adapters | Explicit persistence DTOs, migrations, staged IO, assets and library stores | Editing policy or UI state |
| Bridge | Validated transport DTOs, projections, captured contexts and guarded host requests | A second independent document model |
| Frontend | Rendering, selection, cameras, transient input, reusable controls and workspace layout | Direct committed model mutation |
| Host | OS integration, native lifecycle, window roles and service composition | CAD business rules |

## Source organization

```text
crates/ecad-domain/       Electrical/drawing/library rules and geometry
crates/ecad-app/          Commands, controllers, queries and service contracts
crates/ecad-adapters/     Disk schemas, IO, migrations, tests and examples
crates/ecad-bridge/       DTOs, projections and guarded desktop orchestration
apps/desktop/src/
  workspace/             Shell, tabs, panes, projection/input/effect owners
  shared/                Controls, text, geometry and tool helpers
  editors/               Sheet, template and symbol adapters/controllers
  bridge/                Transport and frontend DTOs
apps/desktop/src-tauri/  Separate native host and capabilities
xtask/                   Local gates and dependency checks
```

Some feature modules remain at the frontend source root. Extract cohesive owners when changing responsibilities; avoid cosmetic moves and catch-all utilities. See [ADR 0067](decisions/0067-frontend-editor-ownership.md).

## Domain boundaries

Device, terminal, conductor, view and representation identities are distinct types. Names/numbers are editable labels. Device occurrences own real terminals; representations refer to them. Multiple drawings, reports or bundled source bodies never create extra physical equipment.

Electrical hierarchy, physical location, logical drawing documents, paper layout and output sets remain separate concepts. A subsystem interface exposes a real internal terminal at each crossed boundary. Cable overview endpoints are distinct from the actual terminal attachments of its conductors. Reviewed grouping/transfers replace exact source/target cable bodies through application commands, retaining every conductor and route; cable membership never rewires terminals. Current reusable subsystem bodies are self-contained local hierarchies; nested reusable dependencies need a later contract.

The planned [connector/cable extension](electrical-topology.md#connectors-and-cable-attachments) adds identified terminal groups for equipment ports and standalone connectors. A cable-end group attachment and its individual core terminations are separate relations. Collapsed and expanded presentations resolve the same actual identities; a map and a detail drawing edit the same authoritative attachments. Connector-local numbering, explicit unused intent and source ownership must be added coherently before these new presentations are delivered. Existing whole-device/subsystem cable endpoints remain the legacy contract.

Batch numbering validates addressed project parameters as one final map, allowing selected label swaps with an exact localized inverse. Preview retains its original conductor selection/revision and proposed values; later delivery cannot regenerate or retarget them. See [ADR 0100](decisions/0100-reviewed-batch-wire-numbering.md).

Properties map typed identities to real fields, with explicit applicability, ownership, constraints and inheritance. Mixed edits skip only inapplicable pairs and fail coherently for invalid/read-only changes. Graphical appearance belongs to representations. Resolve each property through object, view, named style, then project; creation presets copy intent only when creating objects. Equal-valued explicit overrides remain explicit through reset/undo/save. See [ADRs 0009](decisions/0009-electrical-property-contract.md) and [0010](decisions/0010-drawing-defaults-and-styles.md). The [wire-number contract](electrical-fields-and-numbering.md) adds an implemented project occurrence parameter on conductors, editable independently of pinned source bodies; physical attributes retain source ownership through validated conductor bodies and cable-local marking checks. [ADR 0097](decisions/0097-electrical-field-ownership-and-wire-numbering.md) defines this extension.

The [topology contract](electrical-topology.md) now has headless fixed internal links and continuity observations ([ADR 0102](decisions/0102-fixed-internal-links-and-continuity.md)). Fixed links live in source-owned device bodies with device-local IDs, scoped by the remapped occurrence device identity. Commands check indexed device ownership; physical reports retain actual A/B assignments while separate revision-bound continuity components traverse only explicit relations. Source-owned device classification and captured junction/splice creation now use real device terminals, explicit free-end choices and all-view route removals, with one exact transaction ([ADR 0103](decisions/0103-reviewed-junction-and-splice-creation.md)). Classification survives label reconstruction, source mapping and explicit adoption without implying continuity between distinct terminals. Installed bridges now have project-wide identities, complete occurrence mappings, scope/exposure validation and captured exact membership/removal commands ([ADR 0104](decisions/0104-installed-terminal-bridges.md)). Continuity traverses their explicit membership; physical reports and routes retain their wire identities. Cable pairs, screen coverage and screen bonds are now source-owned cable bodies with cable-local IDs scoped by the mapped owning cable ([ADR 0105](decisions/0105-cable-pairs-screens-and-bonds.md)). Complete replacement commands preserve exact history; existing grouping edits retain construction and reject invalid transfers/overview-end changes. Continuity joins screen ports and explicit bonds while ignoring pair membership and coverage. Geometry, ordinary device ownership and cable grouping never infer continuity.

## Project drawing structure

Project → logical drawing documents → ordered sheets is implemented. `ProjectDrawingDocument` is a metadata/membership package; `DrawingDocument` holds drawing geometry; `Document<S>` controls a project session/save binding. They are not interchangeable and do not imply one disk file per package.

Schematics are edited directly on template-backed sheets. Source geometry and exact paper placement remain separate; pointer tools use validated inverse transforms. Covers/generated lists forbid schematic placements. Generated rows retain stable navigation targets instead of copied electrical content. Migration preserves shared/unplaced views, identities, geometry, sheet order and explicit inheritance intent. See [ADRs 0030](decisions/0030-sheet-first-project-documents.md) and [0032](decisions/0032-logical-drawing-documents.md).

Template drafts own complete family histories independently of projects. Saved revisions/variants are immutable and project-bundled; paper is resolved layout, not secretly edited during sheet assignment. Company profiles copy reviewed metadata into projects; rendering never depends on the opening user’s personal profile. Stable variant-owned text/integer/boolean schemas bind sheet-owned values independently of cell geometry. Reviewed document defaults and semantic value maps replace one complete assignment/value snapshot atomically; unmatched values and exact inherited/explicit intent survive undo. Separately reusable title blocks, richer field types and general anchored regions remain extensions. See the [template contract](template-editor-plan.md).

Sheet-owned HierarchyDrawing records now bind explicit functional focus, exact occurrence origins, cable overview bends and stable sheet/interface destinations independently of electrical containment ([ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md)). Their labels and cable/core/structure summaries derive from real current identities. Continuations require the same actual terminal; geometry never establishes connectivity. Complete layout replacement and atomic complete cable-body replacement preserve reference consistency and exact localized history. Source adoption revalidates drawings rather than retargeting removed occurrences. Following exact destinations uses shared editor activation; bounded return history is transient workspace state.

## Symbols, routes and geometry

Immutable symbol revisions contain definition-local artwork/pins, not project device/terminal IDs. A placed representation maps every supported symbol pin explicitly to a real terminal and an owned view-local anchor. Current mapping covers the complete device; multipart/subsets need separate design. Moving a representation moves its anchors and the deduplicated union of touching routes without changing electrical assignments.

Routes reference actual conductors with explicit A/B anchor identity, at most one route per conductor per view. Coincidence, crossings, labels and grid snaps never establish connectivity. Drawing-only deletion preserves equipment/conductors; connected-anchor removal and incompatible electrical changes are guarded.

Numeric layout uses explicit origins/pivots and checked integer micrometres. Simultaneous common-offset anchor movement updates a route once; fully selected orthogonal transforms change every route vertex. Undo stores exact affected geometry rather than applying a reverse movement. Text glyphs remain upright until an explicit orientation contract exists. Snap queries are deterministic, view-scoped and explicit about tolerance/exclusions; current general geometry queries scan linearly. See the [route](decisions/0012-whole-conductor-routes.md), [movement](decisions/0013-origin-layout-and-group-movement.md), [snap/preview](decisions/0014-deterministic-snapping-and-previews.md) and [transform](decisions/0015-orthogonal-group-transforms.md) decisions, plus the [drawing contract](drawing-workflows.md).

## Commands, transactions, and undo

Committed edits pass through application commands. Validate a complete proposal before applying it; failure preserves model, history and checkpoint. A completed drag, compound property edit or adoption is one coherent operation with exact IDs and inverses. Some preflights validate a temporary full-project candidate; no general locality/performance guarantee is implied.

Previews are transient, retain their original session revision and closed command, and commit without re-querying snap targets or reallocating accepted identities. Cancellation and no-ops preserve redo. Session epochs reject foreign/stale work; saved-history positions track dirty state. History is session-local and transaction-count bounded, not durable recovery or a byte budget.

## Action registry and input routing

Menus, ribbons, context menus, palette, shortcuts and native delivery use shared registered availability and one dispatcher. An action can enter a tool/open UI; a committed edit still uses a command. Protect text/IME/local undo, identify native repeats and share a monotonic host input stream, including across detached windows and frontend reloads. Keymap preferences are separate from project data. See the [action contract](keyboard-actions.md).

## Frontend/core contract

Keep internal model, persistence schema and bridge DTOs distinct. Rust validates incoming data. Transport identities, revisions and exact editor values as strings; floats are for scene display only. Error categories and typed targets accompany readable explanations.

The frontend holds revisioned read projections plus transient camera/selection/input/preview state. Delayed work retains the original editor/project/session and revision; closed/reloaded or mismatched contexts reject it. Shared controls and tool state machines use editor-specific coordinate/style/command adapters. One shell hosts sheet, template and symbol surfaces with stable pane bounds and one tab row.

Multiple retained symbol drafts and one template draft coexist with the single desktop project. `ProjectWorkspace<S>` already isolates several project controllers headlessly; the desktop does not yet use it. Future host routing must use runtime handles, since copies/branches can share persistent lineage and object IDs. See [workspace contract](workspace-and-sheet-implementation.md).

## Libraries and revisions

Definitions, immutable revisions and occurrences have distinct identities. Publication is explicit and outside project undo. Consuming projects bundle exact bodies and stay pinned until explicit adoption; recommendations are advisory. Make-local retains ancestry until an explicit undoable forget operation. Indexed pinned ownership applies to every electrical mutator.

Library stores preserve published bodies, validate recommendations, check observed versions and coordinate cooperating writers. Never silently steal retained locks. Known-use discovery is read-only/advisory and labels registration coverage, freshness and last-known references; copied file locations remain distinct from project lineage. Empty results never establish global absence.

Symbol adoption reviews selected same-definition occurrences in one sheet, captures complete pin/terminal mappings and exact route effects, and commits import+adopt atomically. Other occurrences stay pinned. Project-wide review and terminal topology changes remain separate. See [ADR 0084](decisions/0084-explicit-symbol-revision-adoption.md).

## Persistence and external services

Use the application `Document` controller and versioned store contract for ordinary save/reload. Low-level `ProjectStore` saves are unconditional primitives. Successful saves alone move checkpoints; failures preserve live sessions/history. Validated reload renews the epoch and clears history only after acceptance. Unobserved existing save-as destinations are protected.

JSON schemas are explicit, strict, versioned and deterministic. Reject unknown/future data rather than silently discarding it. Preserve earlier canonical envelopes when supported content permits it; new features select their required schema. Legacy v1 project identity requires explicit migration, not an invented load-time ID. Current format capability is in the [checklist](implementation-checklist.md#persistence-and-lifecycle-boundaries).

Staged file replacement and observed-content checks are optimistic, not a filesystem lock against arbitrary writers. Power-loss recovery, permission/path-alias policy, complete concurrent-writer guarantees and multi-file transactions remain unfinished. Git operations and generated exports remain outside authoritative data; Git UI is not implemented by the adapter interoperability tests.

## Derived reports and rendering

Reports derive from actual occurrences/terminals/conductors, retaining every attached end, spare and empty cable. Current-value exports require revision freshness; historical snapshots are explicit. CSV strings are derived outputs with no project/history mutation. Desktop wire-list file export is integrated in legacy, explicitly selected numbered and physical-field formats. See [report contract](connection-reports.md).

Keep scene geometry/style semantics reusable between interactive rendering and future print/export. Native font measurement/PDF parity is not established. Physical footprints/3D assets must retain explicit units, coordinate frames, transforms and stable device references through exchange adapters; do not choose a CAD kernel or Python runtime to reserve future scope.

## Checks and decisions

Core tests run without Tauri; dependency checks forbid concrete IO/UI in domain/application crates. Add local behavior/failure tests with meaningful changes, and measure scaling before adding indexes/caches/concurrency. [Testing strategy](testing-strategy.md) distinguishes core, Chromium and actual native/platform evidence.

[ADRs](decisions) preserve consequential choices, tradeoffs and revisit conditions. They describe their date; the checklist and roadmap carry current status. SVG rendering, file partitioning, history representation, Git implementation and derived indexing remain replaceable behind the contracts above.

## Live connection-label foundation

Immutable connector profiles and sheet-owned label intent live in the drawing aggregate, independent of reusable electrical bodies. A total contact map targets real terminals on one exact device occurrence; generated rows derive from the electrical connection report and preserve all attached ends. Closed application proposals commit only their captured revision through the document controller. Project v28 stores immutable profile bodies and drawing/mapping/style intent; generated connection text and legacy review data are excluded. Bounded captured desktop reviews, shared-batch live projections and measured SVG face/table composition are implemented. Strict request envelopes are separate from DTO read projections. See [ADR 0107](decisions/0107-live-connection-label-core.md) and [desktop integration](decisions/0108-desktop-connection-label-authoring.md).

Manufacturer sources and generic occurrence requirements/selections are project-side electrical data, independent of device constructors and drawing profiles. Closed application proposals commit explicit maps without changing electrical identity. Compatibility retains typed unknowns and rejects declared mismatches; device-only BOM counts real occurrences and guards current exports by session revision. Project v29 stores exact declarations/maps. Reusable sources support part data through explicit headless mapping/adoption as described below. See [manufacturer parts](manufacturer-parts.md) and [ADR 0109](decisions/0109-project-local-manufacturer-parts.md).

Desktop manufacturer reviews capture real occurrence choices and fresh immutable part/contact identities through one registered action. Strict transport DTOs remain separate from v29 persistence. Raw drafts and closed proposals belong to transient bridge state; queued draft changes invalidate proposal tokens and participate in native lifecycle/revision guards. Request guards now have their own controller child module. See [ADR 0110](decisions/0110-captured-manufacturer-part-mapping.md).

Cable manufacturer declarations use separate immutable bodies and part-local core IDs, with project-side state keyed by real cable/conductor identities. Source selection requires a complete bijection, compares independent roles/ratings, existing real nominal areas and complete pair/screen coverage, and never instantiates electrical objects or bonds. Membership, construction and area mutators guard selections before mutation. Project v30 stores exact bodies/maps; part-bearing reusable bodies use v9/library v7/project v31 for explicit headless instantiation/adoption. Revision-bound cable BOM/CSV counts assemblies including empty generic cables and real spares. See [ADR 0111](decisions/0111-explicit-cable-part-core-mapping.md).

Captured cable-part desktop reviews reuse the strict part-review protocol and basic exact-value controls, while cable DTOs/converters remain separate from device and persistence schemas. Independent source groups map only part-local IDs; all real cores, areas, ends, groups and bonds stay authoritative. Transient source edits invalidate closed proposals, participate in lifecycle/input guards and commit through the registered action at their original revision. See [ADR 0112](decisions/0112-captured-cable-part-authoring.md).

## Reusable manufacturer state

Part-bearing reusable electrical bodies now support headless instantiation/adoption. Existing complete electrical maps remap occurrence requirements and selections, while immutable part references and part-local IDs remain unchanged. Pins validate exact source state. Revision review reports catalogue and state changes; localized adoption history restores prior pins, wire numbers and precisely introduced catalogue entries. Equal part references cannot conflict across root/bundled/library bodies. Project v31/body v9/library v7 support this content; local-only parts retain v29/v30 and earlier electrical content retains its compatible envelope. Captured desktop subsystem adoption of bundled revisions is implemented; catalogue workflows and local merge remain extensions. See [ADR 0113](decisions/0113-reusable-electrical-part-state.md).

The captured desktop subsystem review shares strict retained draft/preview mechanics with part reviews and commits a distinct closed `SubsystemAdoptionPreview`. It projects source differences before validation so blocked updates remain reviewable, then exposes actual candidate identities, part compatibility and wire-number effects for accepted proposals. Lifecycle/replay guards include the review; no shared recommendation or catalogue operation implies adoption. See [ADR 0114](decisions/0114-captured-subsystem-revision-review.md).
