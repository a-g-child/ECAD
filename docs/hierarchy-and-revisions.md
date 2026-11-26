# Hierarchy, scale, and shared revisions

Status: project-local containment, explicit terminal exposure, cable grouping, and a depth guard are implemented. Project-bundled immutable revisions, independent occurrences, and make-local ancestry are also implemented. Explicit adoption of exact pins is implemented. Local shared-library publication and explicit recommendations are implemented. Explicit registered-file known-use discovery is implemented. Durable registries, broader discovery, and local-variant merging below remain planned. See [decision 0005](decisions/0005-reusable-subsystem-revisions.md).

This contract concerns electrical subsystems. Symbol catalogue/editing/adoption has a [separate contract](symbol-library-and-editor-plan.md). Bounded desktop overview/detail integration is now implemented ([ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md)); use the [roadmap](roadmap.md) for remaining extensions. Headless subsystem revision adoption does not imply a completed adoption/publication UI.

## Implemented overview/detail integration

A schematic hierarchy sheet has explicit functional focus, separately placed immediate occurrences and existing cable overviews. It never owns the equipment it represents. Interface glyphs/continuations reference real exposed terminals, not copied electrical endpoints or inferred geometry. Detail links target exact occurrence-focused sheets; continuations require source/destination interfaces exposing the same actual TerminalId, including across explicit nested boundary aliases. Multiple sheets and repeated source occurrences retain independent complete representation identities.

Cable inspection projects actual core A/B attachments and pair/screen/bond summaries. Existing cable/endpoint reviews can be entered from the overview, and real core placements are chosen explicitly. Detail edits refresh the same model's overview. Captured native/browser input and editor/tool guards protect navigation; the return trail/cameras/selection stay outside document history. Numeric layout and local subsystem/interface authoring have exact undo, offline persistence and source ownership checks. Referenced deletion/scope changes reject until resolved; compatible source adoption preserves mapped drawing references.

## Target and object boundaries

Target equipment systems roughly at the scale of a car. This includes a complete connected system of devices, connectors, cables, and individual conductors. Building services are outside the initial target. Do not assume automotive-specific standards or vehicle manufacturing workflows solely from the size comparison.

An individual conductor is the finest electrical design element in this scope. Components/devices are the highest ordinary equipment objects before hierarchical composition. Terminals and contacts are connection anchors, not another equipment hierarchy. Cables group conductors and their applicable shield/pair structure. Subsystems compose components and other subsystems through explicit interfaces.

Electrical object relationships and drawing groups are separate. A graphical group does not become a reusable electrical subsystem merely because it can be moved as a whole.

## Scale and bounded work

Hierarchy makes focused editing and reuse possible; nesting alone does not reduce computation. Avoid flattening every nested occurrence and rendering or validating the full expanded project on each edit.

Use explicit subsystem interfaces to support local connectivity queries. Cache immutable definition-derived data by revision, and instance-derived data by the instance/override state it depends on. Recompute affected regions and invalidate dependent results explicitly. Unchanged shared geometry or definitions can be reused without sharing mutable per-instance electrical state.

Render visible views and query relevant objects. Prepare hierarchy summaries for navigation without forcing every sheet to load into the UI. Whole-project validation and reporting still need complete, logically consistent results; incremental or lazy processing must not hide unresolved errors or omit off-screen connections.

Model physical containment as acyclic. Reusable definition dependencies must also reject recursive cycles. A definition can be reused many times without being permitted to contain itself indirectly. Reference links between devices are not containment and may legitimately form electrical cycles.

The initial local hierarchy has a provisional 256-level guard, iterative traversal, and explicit failure diagnostics. Tests cover the boundary and failed reorganization; the scale probe measures depth and unrelated block growth. This does not establish general expanded-instance or memory limits. A shallow hierarchy can still expand enormously when reusable definitions are introduced. Add cancellation and those broader budgets as that work develops; do not silently truncate results.

Define representative fixtures by conductor count, terminal count, devices, repeated subsystem instances, nesting depth, drawing geometry, and assets. Measure document opening, local edits, navigation, validation, memory, and undo growth. Select numeric targets before making performance claims.

Probe usable capacity through representative workloads, controlled growth sweeps, and bounded stress/soak runs. In particular, measure whether adding unrelated subsystems increases the cost of a local edit. See the [scalability experiments](testing-strategy.md#scalability-experiments) for workload dimensions, correctness checks, environment records, and baseline policy.

## Definition, revision, and occurrence

| Identity | Purpose |
| --- | --- |
| Definition ID | Identifies a reusable subsystem lineage independently of its name or location. |
| Revision ID | Identifies an immutable version of that definition and its pinned dependencies. |
| Instance/occurrence ID | Identifies one placed use in a particular project and hierarchy. |
| Definition-local object ID | Identifies a terminal, component, or interface element across compatible revisions. |

The same definition can appear in two projects, or several times within one project. Each occurrence has distinct electrical identity even when it shares the same definition revision. Renaming a subsystem must not change its identity. Typed IDs use canonical 128-bit hexadecimal encoding; complete per-kind mappings relate definition-local IDs to independently placed IDs. Nested reusable dependencies are currently rejected.

Each project records the resolved revisions and enough dependency/asset data to reopen without a central library. A mutable "default" pointer may recommend a revision for new adoption; it is not a substitute for a project's revision lock. Existing occurrences never silently follow the latest default.

Separate occurrence parameters, such as a permitted designation or configured option, from structural edits to a reusable design. Do not treat arbitrary changes to internal wiring as an unexplained parameter override. Define supported overrides and variant behavior before implementing update propagation. The implemented manual slice of the [wire-number contract](electrical-fields-and-numbering.md) adds one specific project-owned conductor occurrence parameter: repeated placement starts unnumbered, compatible adoption retains numbers by placed identity, and published bodies exclude them. Physical attributes remain source-owned; this does not enable general pinned-body overrides.

## Implemented reuse boundary

A revision contains one self-contained local hierarchy. Placement materializes independently editable electrical identities and binds them to that immutable source. Pinned internals are locked; root name and parent are occurrence parameters, and external conductors must use root-exposed terminals. One compound command places the complete occurrence, with exact rollback and undo.

Make-local removes the lock while retaining the original source and ID mapping, including IDs of subsequently deleted internal objects. This is historical ancestry, not a promise that the occurrence still matches its source. Forgetting ancestry is a separate undoable operation. Bundled sources cannot be overwritten or removed while a pin or local origin references them. Importing another revision changes no existing occurrence.

Placement currently caps each occurrence at 100,000 objects including terminals, with a caller-selectable lower limit. This provisional guard is not a project-wide memory budget. Definitions share an immutable body, but occurrence content is materialized; whole-project validation checks it against the source. Ownership indexes keep ordinary mutation guards local; placement and full validation still perform broad scans. The scale probe covers 1/10/100 repeated instances and does not establish production capacity.

## Implemented local shared library

`SubsystemLibrary` stores immutable validated bodies and optional advisory recommendations. Recommendations change only by explicit request; revision IDs are opaque and imply no chronological order. Recommending an earlier revision or clearing a pointer retains all published history. `LibraryPublisher` persists the body and optional recommendation coherently before updating its observed state, and offers explicit reload after conflicts. Even no-op publications check the observed storage version.

`LibraryFile` uses a separate capability schema (through v6; compatible old content retains v1), a canonical-parent path/content token, and exclusive sidecar creation around the complete read/check/write sequence. It enforces append-only bodies at the storage boundary. Canonical parent aliases share a lock; destination symlinks are rejected. A retained writer lock is reported without automatic stealing. This coordinates cooperating local writers; hard-link aliases, uncooperative writers, cross-machine filesystem guarantees, power-loss recovery, and directory durability are outside the current contract.

Explicit import bundles a chosen revision through ordinary project commands. Publication does not modify consuming projects, and project undo does not retract library history. Projects remain self-contained offline. The first executable workflow publishes standalone local hierarchies; extracting an arbitrary occurrence/local variant for publication and durable usage registries remain future work. See [decision 0007](decisions/0007-shared-subsystem-library.md).

## Editing and publishing workflow (broader UI planned)

When changing reusable content, make its scope explicit. Offer:

1. **Keep in this project:** Create a project-local revision or variant with recorded ancestry. Identify whether it affects only the selected occurrence or selected/all matching occurrences in the current project.
2. **Publish shared revision:** Create a new immutable library revision, retaining the previous revision. Offer making it the recommended/default revision for future adoption.

Show known usage when making this choice and explain which occurrences in the current project will change. Do not ask after every keystroke: capture the edit scope when entering reusable-content editing, and review the accumulated change when publishing or completing the edit. The exact UI flow remains open.

Checking for other instances informs the choice; it is not the sole safeguard. A definition marked shared may have unknown consumers even if no other use is currently indexed. Do not overwrite its published revision in place.

Publishing a library revision and updating projects are separate operations. The publish operation must either complete coherently or report failure. Project undo restores project edits; it must not pretend to erase a shared revision that another project may already have adopted. Define publication history/reversion separately, for example by publishing a subsequent revision or changing the recommended revision.

## Known-use discovery

The first headless implementation registers explicit file locations and keeps a rebuildable in-memory usage index. `KnownProjects` loads validated project snapshots read-only through the existing versioned store. It records all bundled source references, distinguishing exact pin roots from local origins; empty sets mean bundled-only content, not placed electrical use. Query results are revision/location pairs, not unique-project or instance counts.

Each registration exposes its last validated summary and most recent explicit operation status: unscanned, observed, matching observed bytes, changed, missing, or unavailable. Failed loads retain historical references and diagnostics; a valid later refresh can replace them. No watcher or continuous freshness guarantee is implied. Batch scans report attempted locations and per-file failures without aborting successful observations. Empty query results never imply global absence, especially when coverage is unscanned/unavailable.

Existing file/parent aliases resolve to canonical keys. Different copies/worktrees retain separate locations even when their project IDs match. Moves need explicit new registration and removal of the old missing entry; the index does not guess whether a copy replaces another. Hard-link aliases are not deduplicated; dangling symlinks are rejected. It follows saved disk snapshots, not unsaved live documents or hidden Git branches. No persisted registry, recursive directory discovery, scan cancellation/budgets, wall-clock age tracking, or desktop lifecycle hooks exist yet. See [decision 0008](decisions/0008-registered-project-usage.md).

The broader intended workflow follows:

Maintain an optional local index of registered projects and their definition/revision references. Refresh it when projects open/save or through an explicit rescan of configured project/library roots. Read project metadata without changing consuming projects. Remote repository discovery and organization-wide catalogues are later capabilities, not requirements for local use.

Show discovery coverage and freshness: "used in these known projects" rather than "used nowhere else". Offline machines, unregistered directories, archived copies, and other branches may contain additional uses. The index is rebuildable metadata and must not be required to open or edit a project.

Use stable identities to find uses, not matching file paths or display names. Registering a moved project and distinguishing a copy from another working tree require an explicit policy to avoid misleading usage counts.

Installed terminal bridges included in a body have complete per-kind ID mappings and independent occurrence identities. Their source-owned memberships are pinned alongside devices and conductors. A project-owned bridge can use exposed pinned terminals in their common immediate scope, but cannot access private terminals. Removing exposure, deleting a referenced terminal or changing its scope during adoption rejects without mutation. Exact rollback/undo includes bridge bodies, mappings and retained Make local ancestry. These capabilities use project v25/body v7/library v5; earlier content retains older canonical envelopes. See [ADR 0104](decisions/0104-installed-terminal-bridges.md).

Cable pairs, screens and bonds included in reusable bodies retain cable-local IDs; complete occurrence identity includes the mapped CableId. Materialization maps every covered/paired core and bonded terminal. Pinned bodies reject edits, compatible adoption preserves surviving complete identities, and newly hidden external bond terminals stop adoption. Make local/rollback/undo retain exact construction and ancestry. Project v26/body v8/library v6 carry construction without adding redundant per-instance maps for cable-local IDs. See [ADR 0105](decisions/0105-cable-pairs-screens-and-bonds.md).

## Adopting updates

The headless implementation provides a typed source-body change report and a validated adoption plan for a selected exact pin. Matching local IDs retain placed IDs; additions require fresh IDs, and removed IDs cannot be recycled for different local objects. Selected plans may execute in one compound transaction. Root name/parent remain occurrence parameters. Commit rechecks the expected binding and all resulting connections, including newly added external references. Undo restores the previous revision, mapping, and content. Adoption retains the v4 electrical mapping format; project v5 adds a separate drawing aggregate without changing those mappings. See [decision 0006](decisions/0006-explicit-revision-adoption.md).

Adoption currently requires one lineage, a stable definition-local root, and stable device ownership of surviving terminals. It rejects local variants rather than overwriting their edits. Interface conflicts return typed model errors without mutation; reconnect/disconnect explicitly, then create a fresh plan. Captured desktop adoption reviews already bundled revisions and displays blocked source differences; interactive conflict resolution, local merge, discovery/default notifications and publication/import UI remain planned. `RevisionChanges::between` can inspect source changes even when an adoption plan fails validation.

When a newer shared revision is available, a consuming project can compare, accept, defer, or stay pinned. Do not silently write changes into closed projects. Reopen/update checks can identify available revisions without forcing adoption or requiring network access.

Before applying an update, show changes to interfaces, terminals, components, wiring, library dependencies, and local variants. Preserve compatible instance identities and parameters. Stable interface/terminal IDs support matching; position in a list or equal display names are not sufficient.

Removed or incompatible interface elements require explicit resolution of external connections. Do not reconnect a removed terminal to a different terminal with the same number automatically. Local structural differences require a deliberate rebase/merge or continued pinning, not automatic overwrite.

Update selected project occurrences as a coherent command with validation, undo/redo, and a reviewable Git diff. Definition revisions are independent of Git commits: Git stores project/library history, while explicit revision IDs identify the reusable content resolved by a project.

## Acceptance scenarios

- Two projects use revision 1 of one subsystem. A local change in project A leaves project B and the shared default unchanged.
- Project A publishes revision 2 and marks it recommended. Project B still opens using revision 1 and can review an available update.
- Project B accepts revision 2, preserving compatible occurrence and terminal identities. One undo restores its previous adopted revision and connections.
- An update removes an externally connected terminal; adoption stops for explicit resolution instead of silently remapping it.
- The known-use index is missing or stale; editing and publication remain safe and do not claim complete discovery.
- A definition dependency cycle is rejected. Deep valid nesting and wide repetition are handled within explicit limits, with cancellation and useful diagnostics.
- Repeated instances share reusable definition data but retain independent assignments, designations, and external connections.
- Open, validate, save, and report the complete representative equipment fixture without dropping hidden or unloaded subsystem contents.

## Next decisions

Choose the representative system and scale fixtures; extend occurrence parameters and structural variants; define nested dependency locks and local-variant update matching; and measure larger shared catalogs and extend registered-file usage with durable workspace configuration and measured scan budgets. Defer automatic cross-project propagation and sophisticated variant merging until the simpler explicit update workflow works reliably.

## Source-owned manufacturer selections

Reusable electrical bodies now include device/connector and cable catalogues, requirements and selections. Instantiation remaps real object identities and retains exact part revisions and part-local maps, including explicit device spares and actual spare cores. Pins require exact source correspondence for all part state; Make local permits edits while retaining ancestry. Explicit headless adoption reports catalogue/state changes and updates one pin atomically, with exact source-catalogue/history restoration on undo. Publication and recommendations do not update consuming pins. Part-bearing content requires project v31/body v9/library v7; older content retains earlier compatible formats. Captured desktop adoption now supports one pin against already bundled revisions; catalogue import/placement and local merge remain pending. See [ADR 0113](decisions/0113-reusable-electrical-part-state.md).
