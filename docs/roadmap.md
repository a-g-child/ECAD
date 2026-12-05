# Delivery roadmap

Current queue as of 2026-11-30. Ordering is a recommended completion sequence based on the working editor and original scope; it is not a promise that these features are implemented. The [capability checklist](implementation-checklist.md) owns status and verification, while linked contracts own detailed acceptance criteria. Update this queue rather than appending parallel roadmaps to feature documents.

## Shared precision drafting

The [drafting usability phase](precision-drafting.md#drafting-usability-phase) takes priority over additional drawing commands. Its first delivery covers vector preselection. Live rectangle width and height and line length and angle work across sheets, symbols and templates. Circles also support linked radius and diameter entry in all three editors. Polygon placement now shares side count, radius and angle controls across the three editors.

### Drafting usability follow-ups

| Task | Reproduce and verify |
| --- | --- |
| Check first-use discovery across the three drawing workflows | Observe exact rectangle entry and edge resize on sheet and template, the wire-at-a-T cut and reconnect, and five equally spaced pins placed on a symbol and wired on a sheet. Record where the designer hesitates or needs a prompt, including the move-versus-resize gesture and the relationship between artwork and pin grids. |

The [precision drafting specification](precision-drafting.md) defines the target workflows. The symbol, schematic and template editors share exact drawing units, grid preferences and primitive creation helpers. Sheet and symbol rectangles currently use closed path storage. The initial inspector work gives rectangular artwork dimensional controls and graphical paths a vertex table. Subsequent milestones should extend these foundations in this order.

| Milestone | Deliverable and acceptance check |
| --- | --- |
| Native geometry | Retain line, rectangle, circle, arc, ellipse and open/closed polyline parameters under stable artwork IDs. Round-trip authored types across save, reload, undo and symbol publication. Read legacy paths in their original order and make conversion explicit. |
| Direct manipulation | Delivered for line, rectangle, ellipse and polyline artwork across schematic, symbol and template editors. Extend the same grip and inspector conventions to future primitive types. |
| Precision | Separate visual, artwork snap and pin grids. Resolve endpoint, midpoint, centre and intersection candidates in document units, then add perpendicular, tangent, quadrant and nearest snaps. Show the chosen candidate. Add cursor-adjacent length/angle and width/height entry, ortho and polar tracking. |
| Primitives and modification | Add rotated and rounded rectangles, polygons and curves. Preview trim, extend, split and join before adding offset, fillet and chamfer. Define intersection tolerances and reject degenerate or ambiguous results. Commit each operation in one undo step. |
| Arrangement | Share reference-point move, copy, rotate, mirror, scale, alignment, distribution, groups and linear, rectangular and circular arrays. Preserve constituent identities and validate conversions. |
| Symbol productivity | Add pin arrays with pitch, orientation and numbering, insertion-origin editing, body sizing and schematic preview. Verify terminal identity and revision adoption separately from artwork. |
| Advanced drafting | Add measurement, nonprinting construction geometry, layers and richer stroke/fill styles. Revisit persistent constraints after unconstrained precision drafting is established. |

The Drawing, Symbol and Template ribbons offer Polygon. After placing the centre, adjust the side count (3–32), radius and first-vertex angle in the live controls. Either dimension can follow the pointer while the other is fixed. Each editor retains the closed outline as editable graphical vertices.

The shared rectangle inspector offers a chamfer setback for graphical artwork on sheets and in symbols. Applying a positive setback bevels all four corners and retains the artwork identity as a closed eight-sided path. Undo restores the rectangle and its resize grips.

Schematic cursor placement and movement now resolve artwork centres and ellipse quadrants. Symbol artwork now shares these geometry references for placement, moves and path vertices. Sheet and symbol tools use the same finite-geometry intersection calculation for straight segments, circles and axis-aligned ellipses. Graphical lines in both editors now offer perpendicular, tangent and nearest-point endpoint construction. Symbol artwork also captures segment endpoints and midpoints and labels coincident reference types. Symbol artwork tools can cycle between nearby snap coordinates. Both graphical Line tools support ortho and 15°, 30° or 45° polar tracking.

Both editors support circle and ellipse placement, exact dimensions, axis handles and centre-preserving radius edits. Sheet curves participate in project save/reload and undo. Browser workflows cover exact placement and centre-preserving resize in both editors, plus cancelling sheet placement and returning from numeric to pointer input. The first usability pass aligned the Dimensions control, exposed its Tab shortcut and labelled resize handles. A designer trying the tools for the first time can now assess their discoverability in normal drafting work.

## Completion target

The smaller [two-device workflow](electrical-authoring-plan.md) is implemented: New project → place/edit symbols → connect/manipulate a wire → inspect navigable drafts → save/reopen → export a real endpoint list. R1 now includes revision-bound diagnostics and explicit conductor-first routing. The bounded R2 template workflow and initial R3 topology semantics are implemented. R4 now joins hierarchy overview and detail within the documented desktop bounds; R5 now has bounded live pinout/connection-label authoring and reviewed legacy geometry import; R6 now has captured device/connector declaration, requirements and explicit mapping reviews; cable-part semantics and captured desktop mapping are now implemented, with headless reusable instantiation/adoption and captured desktop adoption of bundled revisions now implemented.

Then complete the original [controller/conveyor milestone](product-scope.md#first-end-to-end-milestone), which additionally requires coordinated hierarchy views, cable/core assignment, manufacturer mapping and local Git operations. The smaller workflow does not replace that milestone.

## Ordered work

| ID | Outcome | Remaining design/integration | Completion evidence |
| --- | --- | --- | --- |
| R1 · delivered | Complete the two-device workflow | Wire-list CSV export, intentional free-terminal diagnostics/navigation and explicit conductor-first W routing are implemented | Start empty, connect and reshape, save/reopen, undo/redo and export actual endpoint IDs/labels. Cancelled, stale and failed exports preserve project/history |
| R2 · delivered | Finish template saving and project use | Shared saved choices, definition copies, reviewed sheet/document defaults and typed sheet-entry schema/value mapping are implemented | Save template, choose it without opening an authoring draft, apply/undo atomically and reopen offline; later adoption leaves other sheet pins intact |
| R3 · initial semantics delivered | Make electrical edits explicit | Interior vertex handles, all-view reconnect/disconnect and reviewed cable assignment/transfers and bounded spare-core creation are implemented. Cable/spare diagnostics now link to captured reviews. Manual project wire numbers now have property editing, v21 storage and explicit extended reports. Physical colour, exact nominal area and cable-local core marks are implemented with pinned ownership, validated transfers and explicit physical CSV. Reviewed batch numbering now captures selected conductors, validates final-map swaps and commits one exact undo. The [topology contract](electrical-topology.md) now has headless fixed internal links and continuity observations with commands, pinned ownership, versioned persistence and explicit link CSV ([ADR 0102](decisions/0102-fixed-internal-links-and-continuity.md)). Junction/splice classification and captured creation at real terminals are now implemented with explicit all-view route removals and classified inventory CSV ([ADR 0103](decisions/0103-reviewed-junction-and-splice-creation.md)). Installed terminal bridges now have captured membership/removal reviews, independent occurrence mappings, continuity and explicit CSV ([ADR 0104](decisions/0104-installed-terminal-bridges.md)). Cable pairs, continuous screens and explicit bonds now have a captured construction review, strict member/end/privacy guards, independent reusable occurrences, continuity and explicit structure CSV ([ADR 0105](decisions/0105-cable-pairs-screens-and-bonds.md)). R4 now joins these real cable/core identities to sheet-owned hierarchy overviews and details. Junction symbol/anchor placement and existing-device reclassification remain bounded extensions. See also the [field/numbering contract](electrical-fields-and-numbering.md) | Geometry never rewires a conductor; reviewed topology changes and rejected edits retain exact state/history |
| R4 · bounded integration delivered | Join hierarchy overview and detail | Numeric subsystem/device placement and interface continuations, live cable/core inspection with pair/screen/bond summaries, explicit detail/core sheet destinations and guarded return navigation are implemented ([ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md)). Local subsystem/interface authoring uses captured commands; atomic cable replacement preserves overview references. Pointer handles, generic glyph styling and durable navigation history remain extensions. Next: R5 live pinouts and connection labels | Controller/conveyor views agree after either view changes, with repeated occurrences and exact undo/save/reopen |
| R5 · bounded integration delivered | Add live pinouts and connection labels | Captured real-device/profile/copy/mapping authoring, live face/table/combined compositions, shared appearance controls, exact history/storage, reload recovery and reviewed pasted legacy-v1 geometry import are implemented ([ADR 0108](decisions/0108-desktop-connection-label-authoring.md)). Shared publication, custom label templates, file chooser import and generic pointer/bulk tools remain extensions. Next: R6 manufacturer parts | Orientation preserves mappings; real electrical edits refresh every attached end; unapplied import data stays visible during review |
| R6 · bounded desktop integration | Map manufacturer parts | Project-local immutable device/connector declarations, independent requirements, explicit maps, role/interface/rating findings and revision-bound device BOM/CSV are implemented. Captured desktop source/requirements/mapping reviews, explicit compatibility acknowledgement and live-process draft recovery are implemented ([ADR 0110](decisions/0110-captured-manufacturer-part-mapping.md)). Headless cable declarations, actual-core bijections, role/rating/area/construction checks and cable BOM/CSV are implemented ([ADR 0111](decisions/0111-explicit-cable-part-core-mapping.md)). Captured desktop cable declarations/requirements, explicit actual-core maps and compatibility review are also implemented ([ADR 0112](decisions/0112-captured-cable-part-authoring.md)). Headless reusable source instantiation/adoption now preserves exact part state and reports catalogue/state changes ([ADR 0113](decisions/0113-reusable-electrical-part-state.md)); captured desktop adoption now reviews one exact pin and blocks conflicts ([ADR 0114](decisions/0114-captured-subsystem-revision-review.md)). Standalone device/cable BOM views, exact-revision quantities and three guarded native/browser CSV formats are implemented ([ADR 0147](decisions/0147-actual-occurrence-bom-views-and-current-exports.md)). See [part contract](manufacturer-parts.md) | Assign a real part without changing electrical identity; diagnose incompatible ratings/roles/maps and preserve generic-first design |
| UI · in progress | Consolidate command layout and expose missing desktop flows | [UI integration plan](ui-integration-plan.md): Drawing Arrange and nine Electrical/Review groups now have complete dropdowns and saved pins, distinct engineering SVGs and existing workflow access. Remembered Drafting/Inspecting layouts, working-only Library access and richer command discovery are implemented. File consolidation and visible command search are also delivered. A compact workbench visual proposal now covers shared light/dark tokens, dialog/tree/ribbon density and visible choice controls in preferences; the first appearance/theme/density and compact grid-control foundation is delivered. Wider production styling remains pending. Broader group/icon rollout, context/ownership flows and bounded headless-feature integration remain | Commands remain registry-driven; pinning never executes a document operation; affected workflows preserve context, drafts/history and usable canvas space at minimum width |
| R7 | Complete lifecycle and local Git UI | Broader save/discard/cancel flows, recovery/history budgets, working-tree status/diff/commit/branch switching, dirty guards and validated reload. UI flow consolidation feeds lifecycle work; Git interoperability tests do not supply an in-app Git service | Original milestone’s local commit/branch/diff flow works in temporary repositories; failed checkout/reload retains recoverable sessions |
| R8 | Extend retained workspace sessions | Multiple template drafts, desktop `ProjectWorkspace` integration, project-scoped requests/choosers, aggregate close/quit and durable preferences/recovery design | Same-lineage copies with identical object IDs keep independent tabs/history/save targets; late callbacks cannot target another session |

R1 is implemented: captured wire-list export ([ADR 0086](decisions/0086-revision-checked-wire-list-export.md)), navigable draft diagnostics and conductor-first routing ([ADR 0087](decisions/0087-project-diagnostics-and-conductor-first-routing.md)). R2 is implemented through reviewed defaults and semantic sheet values ([ADR 0091](decisions/0091-document-defaults-and-sheet-entry-values.md)). R3’s semantics gate the corresponding additions in R4–R6; part-backed BOM requires R6. R7’s recovery work should be addressed whenever lifecycle changes expose a gap, rather than deferred simply because Git UI comes later. R8 is not a prerequisite for completing one project’s electrical workflow.

The UI queue now follows the [integrated workflow tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21):
context actions and linked picking, active-tool guidance, object search, bounded
read-only tracing, repeated placement, navigation, and explicit ownership flows.
UI3.1 now includes captured electrical explorer and sheet-canvas menus using
existing reviews. UI3.2a adds exact-object explorer/drawing navigation; mixed
context actions, physical destination choice, hover cross-highlighting and
ambiguous picking remain follow-ups. These tasks
refine UI3–UI5 and UI4 integration; they do not replace R7/R8 or the original
controller/conveyor milestone.

## Symbol/MFP assignment tidy-up

The compact workflow in the [symbol/MFP assignment plan](symbol-mfp-assignment-plan.md) is implemented: fixed/selectable symbol, MFP library browsing and default automatic reference matching with optional Custom connections. Offline occurrence bindings and exact history are retained; default-part management sits in the symbol inspector. Requirements, source declarations and BOM/findings are outside this mapper. The [capability checklist](implementation-checklist.md) records verification and aggregate limits. MFP-associated label/pinout integration remains planned and must compose through the connector/cable identities below.

## Connector and cable views

First bounded runtime slice delivered, 2026-11-30. Normal symbol-library cable
attachments, real connector groups, detailed existing-device representations and
selection-only MFP assignment are covered in decision 0167. Authored cable bends,
reusable pinout adoption and multi-port artwork remain follow-through. The
[connector and cable contract](electrical-topology.md#connectors-and-cable-attachments)
extends the existing overview/detail foundation to equipment ports and standalone
connectors. Default mapping is core `1` → pin `1`, `2` → `2`, through unique exact
references; custom wiring remains explicit.

| Slice | Deliverable and acceptance |
| --- | --- |
| 1. Real connector groups | Stable groups of owned real terminals, connector-local references and equipment/standalone ownership. Add commands, pinned/reusable identity handling, offline storage and explicit unused-versus-unresolved intent. Verify two independently numbered ports on one device without duplicating terminals or BOM rows. |
| 2. Cable attachments and mapping | Address an exact connector at each cable end. Validate membership, prepare default exact-reference maps, retain custom links and spare ends, and commit actual conductor attachments with exact undo. Reopening or renaming does not rematch accepted wiring. |
| 3. Shared overview and detail workflow | Draw one cable to one collapsed connector, expose its individual contacts on another sheet, and edit the same attachments through the map or real pin wiring. Place existing objects, navigate to their detail representations and preserve identity through hide/delete/undo. |
| 4. Reusable pinout integration | Associate captured pinout/label definitions with the appropriate MFP sources and explicitly apply them to existing connector/cable identities. Keep publication, project adoption, face geometry and any optional protocol checking separate. |

The first user-facing completion target is the Ethernet example: one cable on the
overview, its actual chosen core-to-pin wiring on a separate sheet, both representing
the same objects. It must support both automatic matching and a saved custom map.
This does not replace the remaining lifecycle, hierarchy or Git milestones.

## Follow-through within established editors

These are extensions, not reasons to replace the shared shell or reopen delivered foundation work:

- **Symbols:** persist library split widths/selected revision, project-wide usage/adoption review, multipart/subset terminal mapping and explicit topology changes. Preserve exact local pin identities and immutable revision pins. [Contract](symbol-library-and-editor-plan.md).
- **Templates:** whole-table insertion/removal, reusable title blocks, richer field types/cross-definition mapping, anchored layout/content regions, explicit sample data and verified standards provenance. Preserve existing legacy layouts and sheet-entry values. [Contract](template-editor-plan.md).
- **Shared tools/layout:** extend common text, primitive, selection and grid modules through real editor adapters. Improve accessibility/overflow and measured scene costs; avoid per-editor copies. [Contract](contextual-editor-integration.md).
- **Outputs:** PDF/print, output preflight, font/image parity, frozen issues and output-set pagination after deterministic layout/content contracts. CSV integration in R1 does not imply these outputs exist. [Sheet contract](sheets-and-templates.md).

## Cross-cutting acceptance

Every implementation slice keeps commands/undo, exact units, stale-target rejection, offline project bodies and text/IME protection intact. Use the relevant [local gates](testing-strategy.md#local-check-profiles); record unavailable platform checks explicitly.

Before claiming release support, execute representative workflows and package/install checks on Linux, Windows and macOS. Establish supported OS/architecture versions, a pinned toolchain, realistic equipment fixtures, history/resource budgets and measured interaction limits. Existing headless probes and Chromium workflows do not establish native capacity or cross-platform acceptance.

## Deferred scope

Split editor groups/floating editors, broad CAD exchange, physical 2D/3D layout and neutral mechanical handoff, automatic routing/sizing/calculations, cloud collaboration and comprehensive standards compliance remain later scope. Preserve their model boundaries now; do not add speculative frameworks. The [product scope](product-scope.md) retains the detailed requirements and open design questions.
