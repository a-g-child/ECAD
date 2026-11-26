# Scope and integration review — 2026-11-10

Historical assessment, superseded by the [current checklist](implementation-checklist.md) and [roadmap](roadmap.md). Several gaps below have since been implemented. Retained for context, not as an active task list.

This is a source/document review and proposed work order, not approval of a new delivery milestone. The original small-system milestone above remains incomplete. The desktop is currently a bounded sheet/template editor over an electrical engine, with strong editing/history foundations; it is not yet an electrical authoring workflow capable of constructing that milestone from an empty project.

### What is already designed and working

Preserve the headless domain/application boundary, stable identities, explicit units, exact command undo, revision-captured previews, separate DTOs/persistence, and project-bundled immutable revisions. The core has executable device/terminal/conductor, cable, interface, nested subsystem, reuse/adoption, inspection/style and report contracts. These are integration foundations, not work to redesign wholesale.

The desktop has working template-backed sheets, a page/electrical explorer, one shared sheet/template tab strip, retained sheet cameras/selection, shared text/primitive controls, atomic inspector completion, template publication, direct library-template selection during sheet creation, and sheet ordering. It remains one project plus one retained template draft. The four slices of the [layout task list](ui-layout-tasklist.md) are delivered; symbol/pinout editors and multiple projects are not implied by those shared surfaces.

### Scope coverage and remaining design

| Original area | Working foundation | Remaining design/integration |
| --- | --- | --- |
| Project lifecycle | Versioned saves/reload, history/checkpoints, conflict detection; desktop creates/opens/saves one project, including the new empty-sheet baseline | Durable recovery, history/resource budgets and explicit concurrent-writer guarantees |
| Generic devices and symbols | Device occurrences own stable terminals; immutable symbol bodies, complete pin mappings, owned anchors, group movement/history and v17 storage now exist in core | Visible placement/rendering/inspection, custom symbol editing, multi-part mappings, device definitions and library UI |
| Electrical wiring | Two-ended conductors with valid free ends, cable membership, hierarchy interfaces, anchors and whole routes | Create versus attach versus draw-existing-conductor interaction; disconnect/reconnect review; wire/core identifiers, physical attributes, junction/splice/shield/pair/bridge semantics; conductor assignment UI |
| Overview/detail and hierarchy | Headless hierarchy, cable overview endpoints, detailed core terminations and occurrence ownership | Actual coordinated overview/detail editing; interface/block placement, stable sheet links, continuation connectors and return navigation; physical locations remain a separate model/design gap |
| Shared libraries and revisions | Subsystem publication/import/adoption and advisory known-use discovery; independent saved template library | Generic device/symbol/wire/cable/part libraries, project-local authoring, publication/adoption UI, conflict review and local-variant merge; durable usage discovery |
| Pinouts and live labels | Identity-based electrical reports; shared drawing/text/picture controls | Connector profile geometry/orientation, contact-to-terminal mapping, live placed labels, editable field ownership and import diagnostics; no existing generator integration is implemented |
| Manufacturer parts | Generic devices can exist without a part | Part schema, electrical roles/ratings, explicit compatibility/mapping, replacement review and representation links; no orderable-part assignment workflow exists |
| Sheets and templates | Structured table edits, variables, paper presets, graphics, pictures, saved pins, sheet creation and generated drawing lists | Shared chooser for existing-sheet/default assignment, Duplicate and revision presentation, reviewed adoption, sheet-entry schemas, reusable blocks, anchors, whole-table insertion/removal and output-region rules |
| Drawing and properties | Whole-object selection/movement, snapping, exact transforms, inheritance/reset, shared inspector sections and primitive placement | Electrical/symbol sub-elements, connection-specific hit priority, route vertex/segment UI, graphical groups/arrays, live attachments, crop/stack/lock and richer style/custom-property editors |
| Workspace and actions | Shared shell/tab hosts, input stream/registry, independent core project workspace, keyboard compilation | Host/bridge multi-project integration, several definition drafts, project-scoped lifecycle, optional splits/durable restore and keymap preferences; native input/menu acceptance remains incomplete |
| Git | Deterministic text and real temporary-repository interoperability tests | Application repository adapter/UI: status, text review, commits, history, local branches, guarded checkout and conflict recovery. There is no integrated Git workflow yet |
| Reports and output | Connection panel plus headless wire/terminal/cable CSV encoders with freshness guards | Export controls/file destinations, navigation from diagnostics, printable/PDF contract, drawing sets and frozen issues, BOM after real part mapping, font/overflow/preflight acceptance |
| Platforms and scale | macOS core/UI checks, bounded native host, synthetic scale probes | Actual native interaction on all targets, supported OS/package matrix, representative equipment fixture, visible rendering/memory/history budgets and cancellation/soak validation |

DXF/STEP/physical layout, full 3D routing, cloud collaboration, hosted catalogues, automatic sizing/routing and broad standards compliance remain deferred as originally scoped. Preserve coordinate/asset/identity boundaries; choosing a CAD kernel, Python runtime or general plugin framework is not needed to close the current gaps.

### Design decisions that should precede more editor code

1. **Electrical creation and connection ownership.** Specify what Place device creates, how repeated symbols reference one device, and whether Wire creates a conductor or draws an existing one. A drawn route must not become topology accidentally. Define cancellation/undo for device plus terminals plus representation, connection previews, free ends, junctions and cross-sheet continuation. The current two-end conductor model is a starting contract, not a complete net/splice/shield design.
2. **Symbol and definition contracts.** Separate graphical primitives, connection pins and semantic terminal mappings. Set definition-local pin identity, physical versus schematic units, style inheritance, multi-part/repeated representations and project-local versus published revisions. A symbol editor uses the shared pane/tab/input/control modules on its own coordinate surface. A new drawing editor must not create electrical equipment merely by drawing text or a rectangle.
3. **Engineering attributes and validation.** Choose the initial terminal roles, wire/core numbering and physical attributes, then define compatible mappings and diagnostics for intentional drafts versus invalid designs. The current Device/Terminal/Conductor fields are deliberately small; do not treat property widgets or graphical stroke widths as engineering data. Define identification/renumbering policy without changing stable IDs.
4. **Hierarchy and coordinated representations.** Define overview-block and cable representations, drill-down destinations, continuation ownership, return navigation and missing-target behavior. Keep document membership, functional containment, physical location and output-set selection separate. Decide how an edit in one representation refreshes other open views without duplicating equipment or report rows.
5. **Reusable content and adoption.** Define a small generic-device/symbol library slice and project-local authoring before a catalogue manager. Reuse immutable publication/pinning patterns while keeping symbol, part, subsystem and template schemas distinct. Review terminal/pin/variant compatibility and retained values explicitly when adopting updates. The existing subsystem adoption engine and the future template/part mapping workflows solve different problems.
6. **Project/editor targeting and lifecycle.** Capture explicit project/session/definition targets in new tools now. Integrate `ProjectWorkspace` into the host when enabling several projects, with one authoritative controller per project, isolated histories and all-project Quit preflight. Multiple template/symbol drafts require their own captured session identities. A broader plugin abstraction or split-pane implementation is not a prerequisite.
7. **Deliverable and issue boundary.** Use the existing CSV encoders for the first desktop export slice, with a captured source revision and reviewed destination. Separately define printable sheet/PDF units, font/asset packaging, overflow, set membership and issue snapshots. Do not equate a saved project, a template revision, a Git commit and an issued drawing revision.
8. **Git and recovery.** Specify dirty-document handling before checkout, failed-save/failed-checkout recovery, conflicted-file detection, explicit reload/history reset, and repository scope for one or several project files. Keep Save and Commit separate. Existing Git fixtures establish interoperability; they do not implement this lifecycle UI.

### Original first-milestone acceptance audit

The numbers refer to the original milestone above. A headless example or a fixture is evidence for the underlying contract, not completion of an interactive acceptance step.

| Step | Current assessment |
| --- | --- |
| 1. Create project/place generic devices | New project and core constructors/commands exist; desktop device/symbol placement is missing |
| 2. Define nested subsystem interface | Core containment/interfaces exist; interactive authoring is missing |
| 3. Draw overview cable | Core cable/endpoints exist; overview placement/wiring UI is missing |
| 4. Detail view, cable definition, assignments | Detailed connectivity/routes exist; reusable cable definitions and assignment workflow are missing |
| 5. Overview/detail agree | Core identity/continuity contracts exist; coordinated interactive views have not been demonstrated |
| 6. Assign manufacturer part | Schema, compatibility/mapping and workflow still need design |
| 7. Connectivity undo/redo across views | Core exact history exists; electrical editing and coordinated-view acceptance remain missing |
| 8. Save/reopen | Implemented for existing projects and shipped sheet/template workflows; future authoring types need their own preservation coverage |
| 9. Review/commit through app | Missing Git integration |
| 10. Conductor change and focused diff | Core/persistence/Git fixtures exist; interactive conductor and diff workflow is missing |
| 11. Create/commit/switch branch | External Git tests exist; integrated lifecycle/branch UI is missing |
| 12. Produce basic connection list | Headless CSV plus desktop read-only panel exist; user-facing CSV destination/export remains missing |
| 13. Styles/defaults/reset/history | Implemented for current drawing/text objects; symbol and physical-wire distinctions need extension with those models |
| 14. Full/mixed property inspection | Implemented for current supported fields; complete symbol, part and physical-wire fields await their real models |

### Recommended delivery sequence

- [ ] Finish the immediate template-use continuity: saved revision/source presentation and the same saved-template chooser for existing sheets and project defaults, using the new-sheet atomic import precedent. This is bounded work on the current surface, not a prerequisite for designing electrical authoring.
- [x] Write the electrical authoring contract around one two-device, two-terminal example: generic definition, symbol pin mapping, Create/Attach/Route behavior, property ownership and explicit undo boundaries. Record consequential model decisions before adding new persisted object types.
- [ ] Deliver one-project empty-project → place two generic devices → connect real terminals → draw/edit a route → inspect validation → save/reopen/undo → export CSV. This is a usable intermediate slice; it does not satisfy the original manufacturer/Git/hierarchy milestone by itself.
- [ ] Extend that same fixture into the controller/conveyor hierarchy, overview cable/detail assignments, stable sheet/interface navigation and a minimal live pinout/table representation. Add the symbol and connector-profile editors through the existing shared shell as their concrete contracts land.
- [ ] Add a minimal explicit manufacturer-part mapping and local Git status/diff/commit/branch workflow, then rerun all original milestone acceptance steps. Defer hosted catalogues, remote authentication and semantic merge beyond this local path.
- [ ] Integrate multi-project hosting and multiple independent definition drafts using the existing workspace contracts; keep new asynchronous operations explicitly scoped before enabling the UI. Treat splits and durable workspace restore as subsequent capabilities.
- [ ] Run native interaction checks during every affected slice, not only at release. Establish the supported platform/package matrix and representative rendering/history/resource budgets before claiming production or car-scale usability. Printable/issued outputs need their own acceptance gate.

### Evidence and status maintenance

This review used the [implementation checklist](implementation-checklist.md), [desktop guide](desktop-prototype.md), [workspace plan](workspace-and-sheet-implementation.md), [template follow-up](template-editor-plan.md), [connection-label proposal](connection-labels.md), [report contracts](connection-reports.md) and [hierarchy/revision contracts](hierarchy-and-revisions.md), with source checks of domain objects, application actions/workspace, bridge outcomes and desktop ribbon/report surfaces.

Key source anchors: [current electrical fields](../crates/ecad-domain/src/objects.rs), [independent project owner](../crates/ecad-app/src/project_workspace.rs), [route command dispatch](../crates/ecad-app/src/action_dispatch.rs), [desktop outcome integration limits](../crates/ecad-bridge/src/outcomes.rs), [working/planned command surfaces](../apps/desktop/src/workspace/ribbon-definitions.ts) and [current report panel](../apps/desktop/src/panels.ts).

Historical checklists mix delivered and prospective work. In particular, table/text/picture editing, template editor isolation, shared tabs/inspector completion and basic sheet workflows must not be counted as entirely missing because an older broad checkbox is still open. Conversely, shared editor infrastructure, a core command or a menu labelled Planned does not constitute a working symbol/pinout/multi-project/Git feature. Update a feature's current status with its implementation and keep remaining design explicitly scoped. Documentation-only review: no new runtime behavior or test execution is claimed.
