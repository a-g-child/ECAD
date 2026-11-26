# Workspace and sheet integration

Implemented: headless `ProjectWorkspace`, logical drawing-document ownership, editable template-backed sheets, page/electrical explorer modes and shared editor tabs. The desktop still owns one project. This contract describes the remaining multi-project integration in [roadmap R8](roadmap.md#ordered-work); it does not imply a multi-project UI. See [ADR 0031](decisions/0031-multi-project-workspace-foundation.md).

## Target and boundaries

One application workspace can hold several projects, each owning its electrical model, drawing packages/sheets, metadata, history, dirty/checkpoint state, save binding and future Git context. Default navigation shows project/document/page roots; electrical structure is selected per project. Sheets share the owning project’s history, not per-tab documents.

Copies, save-as and branches can share persistent project/object IDs. Use a stable process-local open-project handle plus sheet identity for runtime tabs and operations; never infer a target from a name, path or persistent lineage alone. Reload retains that handle while renewing the session epoch. Delayed callbacks retain the original handle/revision.

Actual project drawings use Project → logical documents → ordered template-backed sheets. Electrical hierarchy and output sets remain independent of drawing ownership. Symbol/template and future pinout/part/footprint editors have their own coordinate surfaces and histories. One shared tab row is the confirmed UI; split groups are deferred. See the [tab contract](editor-tabs-plan.md).

## Working foundations to preserve

- `ProjectWorkspace<S>` owns independent `Document<S>` controllers in opening order, explicit targeted edits/actions/save/reload/close and one shared input sequence. It supports duplicate-location focus, save-as reservations, dirty close guards and same-lineage copies using host-supplied normalized location keys.
- Logical documents own stable metadata/membership/order. Every sheet has one owner; derived indexes and exact local inverses maintain it. Legacy ownership upgrades preserve IDs/source geometry/shared views rather than inventing copies.
- Schematic creation creates source view and sheet atomically. Covers/lists forbid schematic placement. Editable paper input uses validated inverse placement transforms, exact source units and blank-sheet Fit.
- Project defaults, document defaults and explicit sheet pins are distinct. Saved template bodies/variants are immutable, bundled and resolved offline. Creation-default changes do not restyle existing sheets.
- Page/electrical explorers and open-sheet tabs work for one project, preserving expansion, cameras, selection and guarded navigation. Explorer sheet reorder is document-local; a flattened move cannot silently reparent sheets.
- Generated drawing-list pages use real stable targets and explicit capacity/overflow; additional pages are created explicitly. PDF/issue output is not implemented.

## Host and bridge integration

| Area | Required integration |
| --- | --- |
| Authoritative owner | Move host document ownership into `ProjectWorkspace`; do not clone documents into bridge/tab controllers |
| Requests/projections | Give project-scoped operations an explicit runtime project envelope; distinguish workspace requests and reject closed/stale targets |
| Per-project transient state | Isolate tools, previews, pending inspector fields, reports and selection/caches; active switching cannot retarget them |
| Native choosers | Capture project/revision before awaiting; normalize paths/aliases consistently, focus duplicate locations and prevent save-as collision with another open project |
| Lifecycle | Close one project independently; preflight all dirty projects/drafts before Close all/Quit and retain every unresolved session on cancellation/failure |
| Shared services | Keep profiles/catalogues/publication workspace-wide; reviewed copies/imports affect only their captured project |
| UI | Multiple project roots, explicit active project, runtime-scoped tabs and reconciled cameras/selection; never deduplicate same-lineage copies by persistent ID |
| Reports/Git | Keep cached rows, current exports, repository paths, checkout/reload and observed file versions tied to their owning session |
| Resources | Render active scenes and load inactive trees on demand; measure aggregate histories/cache memory before claiming multi-project capacity |

Location normalization is a host responsibility, not a guarantee supplied by opaque headless location keys. A failed open/save-as must retain the old session/binding. Initially block unfinished tools on switching unless a real suspension contract is implemented.

## Related extensions

Multiple template drafts, independent source-opening keys and aggregate lifecycle guards are specified in [editor tabs](editor-tabs-plan.md). Several retained symbol drafts already exist; that does not remove the single-template/single-project boundary.

Hierarchical links/continuation connectors, custom fields, reusable blocks and frozen output sets belong to their respective feature contracts and [roadmap](roadmap.md). Saved templates, structured table editing and direct library-template Add sheet are delivered foundations, not prerequisites to implement again.

## Verification gates

Use real temporary projects with identical lineage/object IDs at different locations. Verify independent edits/history/checkpoints/saves, duplicate-open focus, reserved save-as collisions, dirty inactive projects, stale/closed callbacks, close/quit cancellation and failed reload/save preservation. UI tests must verify actual geometry/data and independent roots, not just tab labels.

Retain existing legacy migration, shared/unplaced view, exact override and same-project sheet-navigation regressions. Use the [local profiles](testing-strategy.md#local-check-profiles); available-host tests, native multi-project interaction, Windows/Linux and large-workspace capacity remain separately reported evidence.
