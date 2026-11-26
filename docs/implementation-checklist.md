# Current capability checklist

Line, Rectangle, Circle, Ellipse and Polygon in the sheet, symbol and template editors offer **Keep placing**. With it enabled, each completed shape starts a fresh placement of the same kind. Escape discards the unfinished shape. Undo removes one completed shape at a time. Each workspace remembers its own setting. **Edit → Repeat last shape** (Shift+R on the canvas) restarts the most recently completed two-point shape tool in that editor. Cancelling a different shape or undoing a placement retains the last completed tool for the current session.

In the symbol editor, **Locate off-grid pin** selects a pin that misses the schematic wiring grid. With several such pins, repeated clicks cycle through them in tree order. The canvas pans only if the target is outside the visible drawing area and preserves the current zoom.

While routing on a sheet, the target halo has a caption at the connection point. It names the source or destination terminal, identifies a floating-end join or T junction, and shows a short reason or next step for a blocked join. Blocked section joins suggest a free end, device pin or junction. Direct terminal boundary warnings name the terminal and subsystem. The Properties panel and wire pickers use engineering designations and drawing names in place of internal reference IDs.

In sheet selection mode, hovering over a wire stroke highlights the whole route and shows **Select whole wire**. With that route selected, moving over another span highlights the span and shows its segment number before the next click. Hover a free end to see where dragging resumes routing, a bend grip to identify the bend a drag will move, or a junction dot to see its designation and current count of connected wire ends. Select the dot to keep its designation and count in the status bar and highlight its directly connected wire paths on the active sheet. The count includes undrawn conductors and updates when branches change. Selecting a span shows dashed rings at the ends a cut would expose on this sheet. The selection status distinguishes two free ends, one free end and removal of the last drawn span. For a span touching an attached end, it also names the terminal the wire would detach from. At a junction or splice terminal it shows how many wire ends will remain attached, including wiring on other sheets and undrawn conductors. For a cable core, the preview names the cable that retains the core. A middle cut makes the B-side a standalone wire, and cutting the only span leaves an unplaced spare. If the same conductor is drawn in other views, the preview names each view where the cut removes its entire wire path. The preview identifies any wire number or core mark retained or removed by the cut. On a split, labels beside the two rings identify the A-side and B-side in route order. Only the A-side keeps those markings. Hover the selection status to read the full preview in a narrow window.

For overlapping wire strokes, right-click the shared span and choose **Select other…**. The picker shows each wire’s number, cable or core mark when present, and terminal designations or free ends. Hover or focus an entry to highlight its route. Choose the wire, then click the shared span again to select its segment before cutting.

As of 2026-11-23. This is the current implementation inventory, not the product requirements or a chronological change log. Use the [roadmap](roadmap.md) for remaining work and the [implementation history](implementation-history.md) for earlier delivery evidence.

“Headless” means working Rust behavior without a corresponding complete desktop flow. “Desktop” means a real bridge-backed UI, subject to the platform limits below.

Hovering unselected graphical lines, paths, rectangles and ellipses in the sheet, symbol and template editors highlights their outline. The hover treatment uses a shared drafting colour role and leaves authored artwork and document selection intact. The [drafting usability phase](precision-drafting.md#drafting-usability-phase) tracks the remaining scope and human usability tasks.

After the first rectangle corner, all three editors show signed width and height in the current units. Typing fixes an axis, clearing its field releases it to the pointer, Tab switches fields, Enter places and Escape cancels. Drag placement remains available.

Template artwork shares the schematic and symbol editors’ rectangle and ellipse resize grips, line dimensions and editable vertex table. Select artwork on paper or in the template tree to edit it. Vertex coordinates use paper-space positions in the active display units. Dragging a grip reshapes the selected artwork in one undo step. Dragging its body moves the whole object.

The Drawing, Symbol and Template ribbons offer Polygon. After placing the centre, adjust the side count (3–32), radius and first-vertex angle in the live controls. Either dimension can follow the pointer while the other is fixed. Each editor retains the closed outline as editable graphical vertices.

The shared rectangle inspector offers a chamfer setback for graphical artwork on sheets and in symbols. Applying a positive setback bevels all four corners and retains the artwork identity as a closed eight-sided path. Undo restores the rectangle and its resize grips.

Schematic placement and move tools can snap to the centre of a rectangle, circle or ellipse, and to the top, right, bottom or left point of a circle or ellipse. The tool feedback identifies Centre and Quadrant snaps. Exact numeric entry and snap suppression still bypass these targets.

Sheet placement and movement also offer Intersection at crossings of finite wire and artwork segments in any direction, including T crossings, and where segments or curved outlines meet circles or axis-aligned ellipses. Both editors offer isolated tangencies and round curved intersections to the nearest micrometre. Coincident outlines and overlapping straight segments have no unique target. This is a geometric target and creates no electrical junction. Object snaps highlight the source outline, route or terminal. At an intersection, both source objects highlight. Cycling updates the highlights, and exact input or temporary snap suppression clears them. Sheet paths, shapes, annotations, symbol placement and object moves hold an acquired object snap out to 1.5 times the normal pointer tolerance while no other snap candidate is in range. Exact input and Alt bypass the hold.

Symbol artwork placement, path vertex drags and artwork moves also resolve straight-segment endpoints (including polyline bends and rectangle corners), segment midpoints, centres, quadrants and the same straight and curved artwork intersections, including T crossings. A moving selection excludes all its own artwork from intersection capture. Endpoints take priority within capture distance. The cursor label lists the chosen reference first and identifies other reference types at that same coordinate. When several coordinates are within reach, the cursor shows the target number. Press ] or [ to cycle forward or back before accepting the point. Alt suppresses capture. Pins keep their separate grid policy, and exact dimensions are measured from the accepted start. A marker identifies the acquired position and highlights its source artwork. Both editors use the same marker shapes for endpoint, midpoint, centre, quadrant, intersection and other snap types. An intersection can highlight both outlines. Cycling updates the marker and sources, and Alt clears the feedback. A symbol artwork snap is acquired within 8 screen pixels and stays held up to 12 pixels away while no other artwork target is in capture range.

After the first point of a graphical line, both editors expose a Line endpoint snap selector. Perpendicular projects the accepted start onto a finite edge or a normal contact on a circle or ellipse. Tangent offers either contact from an outside start. Nearest point follows the outline closest to the pointer. The selected relation takes priority within pointer tolerance. Alt and exact dimensions bypass it. Ortho constrains the endpoint to the closest horizontal or vertical axis. Polar projects onto the nearest ray at the selected 15°, 30° or 45° increment. Both use the accepted start. The tracking choice carries across graphical lines in the current session. The sheet and symbol line previews show a thin dashed horizontal or vertical guide within 4 screen pixels of the axis through the start point. The guide is visual feedback and adds no constraint.

Symbol and schematic canvases support cursor-anchored wheel zoom, middle-button drag to pan, Shift-scroll for horizontal pan and Ctrl-scroll for vertical pan.

Sheet, symbol and template artwork show live line length and angle or signed rectangle width and height after the first point. Each dimension can be locked independently while the pointer controls the other. Sheet and symbol ellipses also accept signed width and height for their bounding box. Place or Enter commits one undoable shape using the accepted start and an exact endpoint.

The Circle command in sheet, symbol and template editors accepts a centre and rim point or live radius and diameter entry. The fields are linked. Typing either fixes the size, clearing it returns sizing to the pointer, and Enter places one circle. A diameter must resolve to a whole-micrometre radius. The symbol tree identifies equal-width and equal-height ellipses as circles. Hover over a resize handle to see which dimension it changes. Both tools save equal ellipse bounds. Sheet artwork with ellipses uses project format v33. Symbol library storage stays compatible. The Radius field on circular ellipses with a whole-micrometre radius resizes around their centre.

Sheet and symbol ellipses use the same bounds inspector as rectangles. Resizing keeps the top-left corner fixed and preserves the two defining corners in their authored order.

Both rectangle inspectors expose top-left X/Y, width and height in the active drawing units. Both inspectors also provide line endpoints, length and angle (polar edits anchor the start point, with positive angles counterclockwise from the right), and an editable vertex table with insertion, removal, reverse and closure.

In the sheet and symbol vertex tables, focusing a coordinate highlights its canvas handle. Clicking a handle selects its table row. Rectangle corners participate when editing individual vertices.

Selected schematic artwork lines and polylines expose draggable endpoint and vertex handles. On a closed path the first handle moves both copies of the closing point. Dragging the stroke still moves the whole object.

Sheet and symbol editors highlight rectangular outlines on hover. Select a rectangle for four corner and four edge resize handles. Drag the outline between handles to move it. Alt bypasses grid snapping during resize. Selected sheet and symbol ellipses have four axis handles. Drag one to adjust width or height while the opposite edge stays fixed, or drag the outline to move the whole ellipse.

Double-click a placed sheet annotation to edit it on the drawing. Enter adds a line, Ctrl/Cmd+Enter or clicking outside commits one property edit, and Escape discards the draft.

Symbol and cable libraries have independently resizable category, result and inspector panes. Click anywhere in a result cell to highlight it and inspect its library item. In list view, use the eye button or right-click a heading to choose properties, drag headings to reorder, or click anywhere in a heading and type to filter that column. The filter overlays the title and preserves the header height. Filters combine with catalogue search beside the eye button. Escape clears the focused column filter. Right-click the library root to create a category, or a category to create a child, rename, move or remove it when empty. The Categories toolbar button opens the manual editor. Pane sizes, visible columns, order and column widths are workspace preferences for each library.

The main header combines project commands and global command search. On macOS it shares the native title bar with the window controls. Open sheets from the Pages tree and switch between them with the bottom editor pills.

The [UI design specification](ui-design-specification.md) sets the staged visual direction. The first slice adds the Charcoal default palette, subdued selection and category-coloured ribbon glyphs. The shell uses 32 px pane headers, raised header surfaces, flat side panels with a canvas-facing edge, and a 24 px status strip. The [verification profiles](testing-strategy.md#local-check-profiles) include a three-workflow UI smoke check and named browser runs. The ribbon shows one horizontal row of tools per tab, with 24 px icons above single-line captions, group titles below and a persisted 28 px tab-only layout available from the ribbon, View menu, Preferences and command search. Drawing and definition inspectors and the cable library share native collapsible property headings. Sheet text uses a multiline content editor, shared formatting toolbar, exact X and Y spin boxes and collapsed diagnostic properties. Drawing labels can select compatible project styles and reset local overrides. Templates, symbol text and supported connection-label channels use the same formatting controls, with independent bold and italic toggles beside the alignment groups.

The native cable catalogue opens in its own modeless window beside the schematic (the browser harness uses the application window) with a category browser, sortable results and an inspector that identifies unsaved edits. Column dividers support drag and keyboard adjustment. Proportions persist across sessions and can be reset above the table. Libraries, report panes and management dialogs share a labelled close icon in the header.

Drawing → Symbol opens the symbol library to choose the revision for placement. In this picker, double-clicking a result or pressing Enter continues to placement settings. In the library browser, the same gestures edit the selected revision. Editing a built-in starts a personal copy.

The symbol library groups revision actions beside the preview, identifies unsaved detail and category edits, and shares compact command buttons with the cable catalogue. Symbol results have sticky sortable column headings, and the thumbnail view follows the same order. Symbol and cable lists share draggable, keyboard-adjustable column dividers and each remembers its own widths.

The junction and splice dialog uses named wire ends, reveals route-removal approvals for affected drawings and keeps identifiers in expandable operation details.

Project and Properties pane widths follow the active editor. Drag the inside edge or focus it and use the arrow keys. Widths persist across reloads and reset with **Reset workspace layout**.

## Working foundation

| Area | Headless behavior | Desktop integration and limits |
| --- | --- | --- |
| Document lifecycle | Commands/transactions, exact undo/redo, checkpoints, guarded save/save-as/reload, observed file conflicts and stable lineage | One project; open/save choosers and explicit New project review. Startup still uses a demo. General close/open/quit recovery and overwrite flows remain bounded |
| Manufacturer parts | Immutable project-local device/connector and cable declarations; independent requirements, explicit terminal maps/core bijections, declared compatibility, exact history, closed previews and revision-bound device/cable BOM/CSV; reusable instantiation/adoption with exact part state; project v29/v30 and part-bearing reusable v31 | Captured desktop declaration/requirements/mapping review, explicit unknown acknowledgement, current device BOM and live-process draft recovery. Captured cable-part declarations, exact real-core maps, construction compatibility and live-process draft recovery are implemented. Captured bundled subsystem adoption is implemented; desktop BOM file export remains incomplete |
| Electrical model | Devices, owned terminals, conductors with attached/free ends, cables, hierarchy and explicit boundary interfaces | Generic device/terminal properties, symbol placement, wiring and reviewed cable creation/edit/removal with existing-core assignment/transfers and reviewed creation of new both-ends-free cores; captured local subsystem/interface authoring, numeric hierarchy layouts and guarded overview/detail navigation are implemented; richer hierarchy pointer/style tools and manufacturer fields remain incomplete |
| Reusable subsystems | Immutable bundled revisions, independent instances, explicit import/adoption, make-local ancestry, cooperative library publication and advisory known-use discovery | Captured one-pin adoption review for already bundled revisions; no catalogue import/publication/placement or local merge UI |
| Properties/styles | Typed mixed applicability, inheritance, explicit overrides/reset and separate creation presets | Shared inspectors, atomic captured field completion, project defaults and metadata; unsupported engineering fields are not invented |
| Drawing geometry | View-local real-terminal anchors, whole routes, checked movement/transforms, exact affected-layout undo and deterministic snapping/previews | Sheet and symbol editors support directional and additive marquee selection; group movement, rotation/mirroring, origin alignment/distribution, text/pictures and paths; orthogonal route segment dragging creates elbows; numeric whole-path editing |
| Actions | Central registry/router/dispatcher, captured targets/revisions, keymaps, protected text/IME, repeat/replay handling | Ribbon/menu/palette/keyboard/native paths share dispatch and monotonic input allocation |
| Reports | Identity-based wire/terminal/cable projections and three deterministic CSV encoders with freshness checks | Live connection table/stale refresh and structured revision-bound terminal/free-end/empty-cable diagnostics with exact endpoint/cable review links; registered wire-list CSV export with native chooser/staged output and browser download. Captured revision/client/token checks reject stale exports; terminal/cable file exports remain headless |
| Multiple projects | `ProjectWorkspace` isolates controllers, history, saves and runtime targets | **Not connected to the desktop host**; same-lineage project isolation is proven headlessly only |

## Working visual editors

| Area | Delivered | Boundary |
| --- | --- | --- |
| Workspace | One shared bottom pill row for sheets, one template draft and multiple retained symbol drafts; cameras/selection, tab close/reorder/overflow; stable collapsible panes and contextual ribbon/inspector | One desktop project and one template draft; no split groups or durable workspace/draft recovery |
| Sheets/explorers | Editable template-backed sheets, schematic/cover/generated-list roles, page/electrical explorer modes, explicit view attachment and sheet drag ordering | Explicit hierarchy detail/interface links and return navigation are implemented; multi-project roots and complete document management UI remain incomplete |
| Templates | Independent draft/history; paper presets/margins; structured tables with split/merge, row-specific partitions, dimensions/drag handles and text formatting; literal/variable text, vector artwork and PNG/JPEG/SVG pictures; stable text/integer/boolean sheet-entry declarations, defaults/required status and shared variable bindings | Reusable blocks, richer field types, whole-table insertion/removal, general anchors/regions, sample data and standards-verified profiles remain incomplete |
| Template saving/use | Immutable complete revisions/local library and offline bundles; shared saved chooser for creation/reassignment/defaults with exact identity/source/orientation and saved-layout previews. Captured bodies import with assignments/defaults atomically and undo exactly. Duplicate creates unsaved complete-family copies; Save as new publishes a fresh definition with exact retained history and failure-safe handoff. Project-wide review adopts chosen sheets with explicit variant mapping, live layout/list diagnostics and one atomic import+update. Document defaults require every inheritor; identity-based field copies/literals/default resets retain unmatched values and exact override intent | Cross-definition adoption, richer field types and historical-value deletion remain extensions |
| Shared tools | Common text attributes/variable editing, appearance controls, primitive geometry/tool helpers and captured preview queue | Editors supply coordinate/style/commit adapters; shared infrastructure does not make every tool available in every editor |
| Grid | Symbol editor overlays the schematic grid at the insertion origin, flags off-grid pin connection points and shows the nearest intersection for a selected off-grid pin. Symbol editor ink, pin markers and wiring guides adapt to the light and dark canvas. An independent toggle snaps individual pin placements and drags to the sheet pitch. Artwork retains the symbol grid. Reusable sheet/template/symbol grid contexts, footer toggle, long-press/right-click settings and snap preferences; numeric/Alt bypass | Grid is workspace preference, not project connectivity; template snapping defaults off, symbol snapping on |
| Symbol authoring | Blank/unfinished retained drafts; stable path/ellipse/text/pin identities, direct selection/reshape, mixed groups/arrange, exact draft history and navigable publication validation | Draft persistence/restart recovery and richer electrical pin semantics remain future work |
| Symbol pins | Variable counts, explicit complete terminal mappings, facing/leads, circle/square/triangle/pill markers, movable identifier offsets and shared rendered geometry | No multipart/subset mapping or device-terminal topology editing; labels do not establish connectivity |
| Symbol library | Modeless detached native window, in-app fallback, category→definition→revision tree, search, list/thumbnails, metadata, removal/restore, recommendations and bounded previews | One local writable catalogue; restored revision selection, multi-root distribution and global usage review remain extensions |
| Symbol entry points | Library ribbon → Symbols opens browser; Edit opens main-workspace draft; placed-symbol right-click → Edit symbol captures its exact body; Drawing offers Symbol/Existing placement | Browsing never silently chooses an editor body or places an occurrence |
| Symbol revision adoption | Drawing → More… → Review symbol revision for selected same-definition occurrences on one sheet; artwork/pin/mapping/route review, closed commit and exact undo | Explicit adoption only; other occurrences stay pinned. New/replaced pins need existing-terminal mapping; count mismatch is blocked |
| Connections/deletion | Drawing Wire creates conductor+route in one transaction, reviews existing matches, snaps/highlights connectors in green; drawing Delete preserves electrical equipment/conductors | Conductor-first W chooser selects an existing route or creates geometry only; revision-bound diagnostics locate valid unconnected terminals/free ends. Interior orthogonal vertex handles, exact X/Y editing, all-view endpoint review, cable/core assignment/transfers and reviewed spare-core creation are implemented; manual project wire numbers have optional property editing, exact history and v21 storage; explicit extended CSV export retains the legacy formats. Physical colour, exact area and cable-local core marks are implemented with v22/body v4/library v2 storage and explicit physical CSV. Reviewed batch numbering under the [field contract](electrical-fields-and-numbering.md) captures real conductors, preserves/fills or explicitly replaces numbers and validates final-map swaps with one exact undo; waypoint insertion/removal UI also remains incomplete |

## Topology: conductive links and cable construction

The [topology contract](electrical-topology.md) now has implemented device-local fixed internal links, ownership-checked insertion/removal commands and deterministic revision-bound continuity observations ([ADR 0102](decisions/0102-fixed-internal-links-and-continuity.md)). Physical reports retain actual conductor endpoints and expose link memberships separately; an explicit headless link-membership CSV has current/historical variants. Project v23, reusable body v5 and library v3 retain links offline, including independent pinned occurrences and explicit adoption/Make local history. Source-owned equipment/junction/splice classification, captured one-terminal creation and explicit device-inventory CSV are now implemented ([ADR 0103](decisions/0103-reviewed-junction-and-splice-creation.md)). The desktop review chooses real free ends and explicitly approves every affected route removal; it creates no symbol/anchor or replacement wire. Creation and all-view geometry undo together. Classification is preserved through source mapping, adoption, label edits and offline storage. Installed terminal bridges now support scope/exposure-checked membership and removal, captured desktop reviews, independent pinned occurrence mappings/adoption, exact undo and separate revision-checked membership CSV ([ADR 0104](decisions/0104-installed-terminal-bridges.md)). Cable pairs, continuous screens and explicit bonds now have cable-local identities, member/end/privacy validation, exact reviewed history, independent reusable occurrences/adoption, continuity and explicit structure CSV ([ADR 0105](decisions/0105-cable-pairs-screens-and-bonds.md)). The existing cable dialog supports a separate complete construction draft; grouping edits preserve its records and reject invalid transfers. Construction artwork and manufacturer specifications remain extensions; existing-device reclassification and richer junction placement are extensions. The roadmap owns the next implementation slice.

## Hierarchy overview and detail

Sheet-owned hierarchy drawings now reference real occurrences, interfaces and cables with explicit functional focus, numeric origins, detail links and same-terminal continuations ([ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md)). Clicking a cable lists its actual cores/terminations and pair/screen/bond counts, opens exact real core placements or invokes existing cable/endpoint reviews. Overview/detail changes share the same physical model. Guarded return navigation preserves per-sheet cameras/selection and stays outside project undo. Local subsystem creation, device scope movement and terminal exposure/removal use captured commands. Referenced deletion/reorganization rejects; exact layout history and independent pinned occurrence references survive save/reopen and compatible adoption. Atomic complete cable replacement preserves surviving overview references during grouping edits.

This bounded integration uses fixed semantic glyphs and numeric layout. Hierarchy glyphs are separate from generic drawing selection/move/style controls and real terminal anchors; pointer placement/bend handles and durable navigation history remain extensions. Functional focus does not make a sheet the owner of its electrical objects. Project v27 carries drawings/links; electrical body v8/library v6 stay unchanged and reject reusable drawing-bearing content.

## Persistence and lifecycle boundaries

- Project, library and bridge DTOs are separate. Current project readers support through v31 (part-bearing reusable electrical bodies; v30 adds cable part declarations and explicit actual-core maps; v29 adds project-local device manufacturer declarations and explicit occurrence mappings; v28 adds immutable connector profiles and sheet-owned live label intent; v27 adds sheet-owned hierarchy drawings/links; v26 adds cable pairs/screens/bonds; v25 adds installed terminal bridges; v24 adds source-owned device classification; v23 adds device-local fixed internal links; v22 adds source-owned physical conductor values; v21 adds project wire numbers and v20 adds sheet-entry schemas/values); nested template v9 carries declarations, and v8 text-format bodies are accepted; rich symbol bodies use nested schema v2, and custom pin marker/identifier offsets require v3/project v19. Nested electrical body v9/library v7 add part declarations and source-owned requirements/maps; body v8/library v6 add cable construction; body v7/library v5 add installed bridges and occurrence maps; body v6/library v4 add classification; body v5/library v3 add fixed internal links; body v4/library v2 retain physical attributes; old bodies/catalogs keep body v3/library v1. Compatible content retains earlier canonical envelopes. These are evolving prototype formats, not a finalized interchange promise. See [ADR 0085](decisions/0085-symbol-connector-graphics-and-identifier-placement.md).
- Published bodies are immutable and projects bundle exact revisions for offline use. Saving a library revision, changing a recommendation and adopting it into a project are distinct operations. Library writes are outside project undo.
- File change detection is optimistic, not a filesystem lock. Cooperating library writers use locks; retained locks are reported, not stolen. General project locking, power-loss recovery, path-alias/permission policy and multi-file transactions remain incomplete.
- Undo/history and unfinished editor drafts are session-local. No general autosave/restart recovery or byte-based history budget is claimed.
- Pinout labels/import now have bounded desktop authoring/review/rendering over headless commands, projections and storage; shared profile publication and custom templates remain extensions. Parts/BOM, Git UI, PDF/print/frozen issues and mechanical exchange remain future integrations. Headless Git interoperability tests do not provide an in-app Git workflow.

## Live connection labels — bounded R5 integration

Project-bundled connector profiles have immutable definition/revision references, profile-local stable contacts independent of printed identifiers, schematic integer geometry and explicit optional opposite-face geometry. No generic gender/view mirror is inferred. Additional sheet-owned representations refer to real devices and map every contact explicitly to a distinct real terminal of that exact occurrence or to an unmapped state. Labels never create devices, terminals or wires. Face/table/combined compositions now render as live measured SVG, with complete wrapping contact tables and explicit paper-overflow/template-overlap warnings.

Validated commands and closed revision-bound proposals preserve complete appearance, mapping and geometry intent with exact undo/redo and rollback. Live reports retain every contact, every attached ordered conductor end (including both self-loop ends), actual opposite terminals/free ends, wire numbers, physical fields and cable membership. Shared object/view/named-style/project resolution preserves equal-valued explicit overrides. Referenced profile/device/sheet removal rejects; mapped-terminal removal during source adoption rejects rather than remapping by labels. Profiles and labels remain outside reusable electrical bodies. Project v28 persists only source intent, not generated connection values; compatible earlier documents keep their canonical envelopes.

The bounded Pinout Generator document-v1 import returns immutable geometry plus unapplied assignment text/colours, presentation data and diagnostics. It requires explicit schematic unit conversion, retains front/rear as unverified views, reports rounding and 64-segment curve conversion, and rejects unknown fields/kinds, dots, arbitrary rotations and ambiguous/invalid contact geometry. No source files are modified. Captured desktop reviews now show converted geometry and every unapplied assignment/colour/presentation value before applying geometry only. Project-local profile/copy/device/label authoring, registered actions, shared appearance controls, reload recovery and complete face/table composition are implemented. Shared profile publication, custom label templates, file chooser import, output pagination and generic pointer/bulk-inspector integration remain extensions. See [ADR 0107](decisions/0107-live-connection-label-core.md) and [desktop decision](decisions/0108-desktop-connection-label-authoring.md).

The registered unbound `project.connection_labels.edit` action owns profile/mapping/import/placement review for menus, palette and remapped keys. The generic-seven arrangement supplies explicit schematic faces; custom numeric geometry and outlines create immutable local copies. Label device/profile changes clear draft maps instead of guessing assignments. SVG activation/context actions edit the whole label; all generated electrical fields remain read-only. The batch shares one electrical report. New labels copy text/stroke presets once, and shared FontPalette/named-style/colour/dimension controls retain sparse appearance intent. Retained submitted preview drafts participate in native dirty/revision keys and recover after webview reload with a fresh-preview requirement. Strict request envelopes were extracted from DTO projections; controller/transport files remain below their 800-line extraction triggers.

## Recorded verification

Latest R5 bounded desktop verification: **2026-11-19, macOS/aarch64**. All **41 focused Rust tests** passed: five new captured connection-label/profile/import/reference tests, fourteen headless label/profile/style/adoption/import tests, twelve registry/router tests, eight hierarchy layout/storage/navigation tests and two physical-property/report tests. Coverage includes complete live seven-contact/multiwire/self-loop rows, explicit unmapped states, exact saved editor coordinates above 2^53, immutable copies, stale/foreign/replayed preview rejection, matching-invalid token revocation, retained submitted drafts, save-as/dirty protection, scoped occurrence references and identity disambiguation. Registry inventory is now **122**. The final nine test executables were built with offline/locked Cargo and completed in three independent local workers; no remote service or mocked electrical model was used.

All **three new browser workflows** passed against the real Rust host: explicit seven-terminal device/profile/map creation and preset copying, face changes/rotation with unchanged maps and exact undo/save/reopen, live long wire values and all contact rows, numeric placement and paper/template overlap, custom copies without adoption, IME/repeat/edited-preview protections, geometry-only legacy import with every unapplied value, unsupported import retention and recovery of the last submitted preview after reload. Numeric-aware contact display, measured caption placement and compact text-bound table rows were checked visually. The browser inventory is now **157**. Cold host startup used the bounded startup-only `ECAD_UI_STARTUP_TIMEOUT_MS=300000` override; normal interaction timeouts were unchanged. Aggregate build locks/startup affected wall-clock totals; these are not interaction or capacity benchmarks.

Rust formatting, dependency boundaries, warning-denied workspace all-target Clippy, both workspace doctests, warning-free rustdoc, frontend formatting/typecheck/build, and `cargo xtask desktop` including both native-host tests passed. The final bridge display/reference changes also passed bridge all-target Clippy and the native gate. `cargo xtask full` and `cargo xtask ui` were attempted: their long aggregate runs were stopped after **9 tests in 2 executables** and **47 tests in 15 executables**, respectively, while the independent focused checks above completed. **Complete full/UI aggregate coverage is not claimed.** Browser tests remain loopback Chromium workflows, not native interaction automation or Linux/Windows validation. Shared publication, custom templates, file chooser import, generic pointer/bulk tools, pagination and unsent-draft/crash recovery remain explicit extensions in [ADR 0108](decisions/0108-desktop-connection-label-authoring.md).

Latest R5 headless connection-label verification: **2026-11-19, macOS/aarch64**. All **54 focused Rust tests** passed: fourteen new connection-label/profile/style/adoption/import tests and forty existing cable-construction, hierarchy, fixed-link, junction and terminal-bridge tests. Coverage includes the generic seven-contact fixture, every attached ordered end and real/free destination, drawing-copy physical counts, unmapped versus unconnected contacts, explicit alternate geometry/mapping preservation, immutable profile copies, equal-valued style intent, exact coordinates above 2^53, stale proposals, rollback, guarded removal/adoption, strict canonical v28 loading and retained unapplied legacy values. The five profile/style/import tests were rerun successfully after adding rejection of outlines collapsed to one point by unit conversion. Both workspace doctests, warning-free rustdoc, dependency boundaries, Rust formatting and diff/66 local documentation-link checks passed. `cargo xtask desktop` passed frontend formatting/build, native Clippy/build and both native-host tests. No browser workflow was added or run for this headless slice.

`cargo xtask full` passed boundaries, formatting and all-target Clippy, then was stopped at the aggregate all-target test stage after the prolonged local startup/build-lock delays. The full aggregate runtime suite is **not claimed complete**. The final all-target Clippy rerun after the outline guard also passed with warnings denied. Source tests remain offline/local; no Pinout Generator tests were executed and no source files there were changed. Desktop profile/mapping/import review, action registration and complete face/table rendering remain the next R5 slice.

Latest R4 hierarchy overview/detail verification: **2026-11-19, macOS/aarch64**. All **114 focused Rust tests** passed: five new hierarchy layout/application/persistence/reuse tests, three new captured bridge/navigation tests, eighteen adoption tests, nine cable-review tests, eight cable-construction tests, eleven connection-report tests, eight hierarchy-workflow tests, five project-page tests, three sheet-workflow tests, five endpoint-review tests, eleven fixed-link tests, nine junction-authoring tests, seven terminal-bridge tests and twelve action-registry/router tests. Coverage includes real overview/core agreement, independent pinned occurrence references and adoption, same-terminal continuations, wrong-scope/dangling/deletion guards, exact/no-op/stale/rollback history, strict canonical v27 boundaries with earlier content/CSV unchanged, explicit core placement and return destinations, replay/foreign review rejection and exact bridge/save coordinates above 2^53. Registry inventory is now 121 with explicit metadata checks for both hierarchy actions. Atomic complete cable replacement retains construction, membership indexes and surviving overview references.

All **three new real Rust-backed Chromium workflows** passed on the final UI: subsystem/detail and interface continuation navigation, exact core placement selection after sheet activation, transient return history, live pair/screen/bond summaries, endpoint editing from the overview with updated real terminations, numeric layout/invalid-coordinate retention, exact undo/redo, saved-project host restart, local subsystem creation/device movement/terminal exposure and rejected-move preservation. SVG glyph controls protect ordinary control-owned keys, native repeats and IME activation; review drafts protect IME and edited-preview tokens. Repeated-name choices show stable IDs. There are **154 registered browser workflows**; this slice ran the three new workflows separately with authorized loopback access and the existing bounded startup-only ECAD_UI_STARTUP_TIMEOUT_MS=300000 override. Initial browser fixture inheritance/selector/label assumptions were corrected before the final passes. The run spanned a session interruption; its wall-clock duration is not an interaction-latency measurement.

Final dependency boundaries/workspace formatting, all-target Clippy, compilation of all **157 test/example executables**, workspace doctests, strict rustdoc, frontend formatting/build and the desktop profile passed. The native-host profile includes formatting/Clippy/two Rust tests; browser checks do not establish physical native interaction. The required aggregate full/UI runs were stopped during prolonged serial startup: full completed **ten executables (67 tests)** and UI **five bridge executables (19 tests)** without failures before stopping. Their remaining aggregate behavior is **unverified**; UI did not reach its browser stage. Task-owned verification processes completed or were stopped. No package/install, Linux/Windows, scale or production-latency acceptance is claimed.


Previous R3 cable-construction verification: **2026-11-19, macOS/aarch64**. All **95 focused Rust integration tests** passed: eight new construction/domain/application/persistence/reuse tests, three new bridge protocol tests, nine existing cable-review tests, seven terminal-bridge tests, eleven fixed-link tests, nine junction-authoring tests, eighteen adoption tests, eleven connection-report tests, four cable-review protocol tests, three terminal-bridge protocol tests and twelve action-registry/router tests. Coverage includes pair/coverage without conduction, overlapping unbonded screens, explicit A/B ports/bonds and real drain ends, exact physical-state preservation, transfer/release/end guards, invalid/dangling/duplicate references, complete construction removal, label reconstruction, no-op/checkpoint/redo behavior, late rollback, pinned ownership, independent source occurrences/adoption, external exposure and strict project v26/body v8/library v6 boundaries with older canonical data unchanged. The registry inventory is now 119 with explicit metadata checks for all five junction/bridge/construction actions. Earlier lint wrappers and stale version/inventory assertions were corrected before the final passes.

Both new real Rust-backed Chromium workflows and the existing cable-transfer workflow passed: complete pair/screen/bond review, grouping/construction draft isolation, unchanged wires/numbers/drawing, explicit CSV download, exact undo/redo, saved-project host restart, invalid-reference retention, edited-preview revocation, cancellation and IME protection. There are **151 registered browser workflows**; this slice ran the three focused workflows separately with authorized loopback access and the existing bounded startup-only ECAD_UI_STARTUP_TIMEOUT_MS=300000 override.

Final dependency boundaries/formatting, workspace all-target Clippy, compilation of all **155 test/example executables**, separate workspace doctests, strict rustdoc and the desktop profile passed. The desktop profile includes frontend formatting/build and native-host formatting/Clippy/two Rust tests; it was rerun after parser lint cleanup. Required aggregate full/UI profiles were stopped during prolonged serial executable startup: the final full run completed **seven executables (51 tests)** and UI **eleven bridge executables (36 tests)** without failures before stopping. Complete aggregate behavior remains **unverified**; the UI profile did not reach its browser stage. Task-owned verification processes completed or were stopped. No physical native interaction, package/install, Linux/Windows or scale acceptance is claimed.



Previous R3 terminal-bridge verification: **2026-11-19, macOS/aarch64**. All **63 focused Rust integration tests** passed: seven new domain/application/persistence/reuse tests, three new captured terminal-bridge protocol tests, four existing junction-review protocol tests, nine junction-authoring tests, eleven fixed-link tests, eleven connection-report tests and eighteen adoption tests. New coverage includes common immediate scope, strict duplicate/missing references, independent redundant bridges, continuity without physical rewiring, exact insert/replace/remove/no-op/history/checkpoints, late-failure rollback, stale contexts, pinned ownership and exposed/private terminal policy. Source mappings/adoption preserve independent bridge identities; adoption that hides a terminal used by a local bridge rejects without mutation. Strict project v25/body v7/library v5 boundaries, canonical older content, offline reopening, explicit membership CSV and current-value export freshness passed.

Both new real Rust-backed Chromium workflows passed: bridge creation/replacement/removal, exact undo/redo, unchanged wires/numbers/drawing, explicit CSV download, saved-project host restart, invalid-preview retention, edited-preview invalidation, cancellation and IME protection. There are now **149 registered browser workflows**; this slice ran the two new workflows separately. The final focused run used authorized local loopback access and the existing bounded startup-only ECAD_UI_STARTUP_TIMEOUT_MS=300000 override. Initial test-only failures (revision-object comparison and repeated Save As to an already existing destination) were corrected before the final passes.

Core dependency boundaries, workspace formatting, all-target Clippy and all-target test compilation passed. Separate workspace doctests, strict rustdoc and cargo xtask desktop passed; the desktop profile includes frontend formatting/build and native-host formatting/Clippy/two Rust tests. The required aggregate cargo xtask full and cargo xtask ui runs were stopped after prolonged build/executable startup delays: full completed one executable (two tests) and UI one bridge executable (three tests), without failures before stopping. Their remaining aggregate behavior is **unverified**; the UI aggregate did not reach its browser stage. All task-owned verification processes completed or were stopped. No physical native interaction, package/install, Linux/Windows or scale acceptance is claimed.


Previous R3 junction/splice verification: **2026-11-19, macOS/aarch64**. All **53 focused Rust integration tests** passed: nine new creation/classification/persistence tests, four new bridge protocol tests, eleven fixed-link regressions, eleven connection-report regressions and eighteen adoption regressions. Coverage includes explicit free-end fan-out and self-loops, empty drafts, complete hidden-view removal approval, exact route/identity/number/history preservation, late-failure rollback, stale/equal-content contexts, replay and invalid-preview guards, pinned/subsystem/cable restrictions, independent source adoption, strict project v24/body v6/library v4 boundaries and classified inventory freshness with legacy formats unchanged. The bridge tests now assert that both new actions are available on desktop surfaces; an initial missing capability registration was corrected before the final passes.

Both new real Rust-backed Chromium workflows passed, including junction/splice creation, all-view route approval, cancellation, exact one-step undo/redo, saved-project Rust-host restart, inventory download, retained invalid input and IME protection. Earlier attempts exposed sandbox-denied loopback binding and cold-host startup delays. The final focused run used authorized local loopback access and `ECAD_UI_STARTUP_TIMEOUT_MS=300000`; editor/assertion waits were unchanged. The harness now reports early host exits/output and supports that bounded startup-only override. There are **147 registered browser workflows**; this slice ran the two new workflows separately, not the whole browser suite.

Final formatting/dependency boundaries, all-target Clippy, all-target test compilation, separate workspace doctests, strict rustdoc and `cargo xtask desktop` passed. The desktop profile includes frontend formatting/build and separate native-host formatting/Clippy/two Rust tests. Final aggregate full/UI runs were stopped after bounded launch/build delays: full completed **10 test executables (65 tests)** and UI completed **9 bridge executables (31 tests)** without failures before stopping. Complete aggregate behavior remains unverified. Older pre-fix/sandboxed attempts were superseded by these final results. Task-owned verification processes completed or were stopped. No physical native interaction, package/install, other-platform or scale acceptance is claimed.

Previous R3 fixed-internal-link verification: **2026-11-19, macOS/aarch64**. All **59 focused integration tests** passed: eleven new fixed-link/continuity tests, eighteen adoption tests, eleven connection-report tests, three physical-conductor tests, twelve reusable-persistence tests and four manual-numbering tests. Coverage includes explicit versus inferred continuity, redundant/higher-degree links, both-free spares and self-loop multiplicity, cable grouping without continuity, typed membership/reference rejection, exact device-body/label/history preservation, late-failure rollback with redo/checkpoints, independent pinned occurrences, Make local ancestry and adoption, strict project/body/library capabilities, offline reopening, legacy CSV compatibility and guarded explicit link CSV. The new symbol-envelope regression verifies nested symbol schemas alongside numbered/link-bearing projects and rejects future symbol data.

Formatting/core dependency boundaries, workspace all-target Clippy, all-target test compilation, separate workspace doctests and strict rustdoc passed. The aggregate `cargo xtask full` was stopped after bounded build/startup delays: all-target compilation completed and 18 test executables passed (114 tests), with no test failures before stopping. The remaining aggregate behavior is unverified. A list-only concurrency diagnostic also encountered 90-second executable-startup timeouts and was stopped; its output is not test evidence. All task-owned verification processes were stopped or completed. Browser/native workflows and scale probes were not rerun for this headless slice; earlier UI/platform evidence below remains historical.

Previous R3 reviewed batch-numbering verification: **2026-11-18, macOS/aarch64**. All **37 focused Rust tests** passed: five numbering application/persistence tests, four captured bridge protocol tests, four manual-number regressions, twelve property-workflow regressions and twelve action-registry/router tests. Coverage includes sorted/deduplicated real targets, fill-only sequence consumption, literal patterns and exact integer boundaries, project-wide collisions without skipping, final-map swaps, late-failure rollback, no-op redo preservation, stale/equal-content undo contexts, pinned occurrence parameters with unchanged physical/source bodies, exact undo/redo/offline reopening, invalid-preview token invalidation, replaced/cancelled reviews and shared input replay rejection.

Three real Rust-backed Chromium workflows passed: both new batch workflows and manual numbering compatibility. The new workflows verify large integer strings beyond JavaScript's safe range, global collisions, invalid-input recovery, captured rows, cancellation, replacement swaps, IME protection, exact one-step history and offline reopening. Their selection-count locator was corrected before the final pass. Formatting/boundaries, all-target Clippy, workspace all-target test compilation, separate doctests, strict rustdoc, frontend formatting/build and `cargo xtask desktop` passed.

The aggregate `cargo xtask full` and `cargo xtask ui` were attempted and stopped after bounded build/executable-startup delays. Full completed 4 test executables (32 tests), and UI completed 4 bridge test executables (15 tests), without failures before stopping. Complete aggregate behavior remains unverified; focused results are not completed aggregate gates. The last complete broad Chromium run passed 137 workflows during R2; R3 workflows passed separately (145 now registered). No physical native interaction, package/install or other-platform acceptance is claimed.

| Check | Recorded result |
| --- | --- |
| `cargo xtask full` | 2026-11-19 junction/splice slice: formatting/boundaries/all-target Clippy and all-target test compilation passed; final bounded aggregate completed 10 executables (65 tests), with remaining behavior unverified. Separate 53 focused integration tests, workspace doctests and strict rustdoc passed. Latest complete aggregate pass: 2026-11-12 |
| `cargo xtask ui` | 2026-11-19 junction/splice slice: bridge compilation and 9 aggregate executables (31 tests) passed before bounded stop; aggregate behavior incomplete. Separate four focused bridge tests, two new browser workflows and frontend checks passed. Latest complete aggregate pass: 2026-11-16 (129 workflows) |
| `cargo xtask desktop` | Passed 2026-11-19 for junction/splice creation and inventory export: frontend checks and separate native-host formatting/Clippy/two Rust tests |
| `npm run desktop:build -- --debug` in `apps/desktop` | Passed 2026-11-12 on available native host; not rerun for R2 saved-template choices |
| `npm run test:native-library` | Passed 2026-11-12: actual Tauri/WKWebView DOM-driven library/editor smoke, including saved project handoff, revision review and wire-list export availability; not rerun for R2 saved-template choices |

The native smoke is not physical pointer/keyboard/IME/accessibility automation. Native dialogs/dragging, installed font/output parity, Windows/Linux execution and package installation remain separately unverified. Scale probes are bounded experiments, not a car-scale capacity guarantee. Commands and coverage are defined in the [testing strategy](testing-strategy.md).

## Manufacturer parts: first headless R6 slice

Implemented: immutable project-local device/connector declarations; independent occurrence requirements; explicit total real-terminal maps with physical spares; kind/interface/role and exact integer rating checks; explicit acceptance retaining unverified findings; ownership-checked atomic commands and closed previews; revision-bound actual-device BOM and current/historical CSV; strict project v29 persistence. See [contract](manufacturer-parts.md) and [ADR 0109](decisions/0109-project-local-manufacturer-parts.md).

Pinned devices require Make local; ancestry and exact undo remain. Reusable-source publication rejects part data until instantiation/adoption supports it. Electrical body v8/library v6 are unchanged. Reusable-source adoption, shared publication, procurement and richer engineering checks remain incomplete. No manufacturer catalogue or certification is supplied.

Verification on macOS/aarch64: all 10 new manufacturer-part tests and 49 neighboring pinout/adoption, internal-link, junction, terminal-bridge, cable-structure and hierarchy tests passed across eight integration executables. Both workspace doctests, warning-free workspace rustdoc, final formatting, dependency boundaries and workspace all-target Clippy with warnings denied passed. `cargo xtask full` was invoked; after roughly 20 minutes overall its aggregate test phase was still compiling and was stopped. That aggregate runtime gate remains incomplete, rather than passed. The focused suites were compiled offline/locked and run with bounded process concurrency; cold executable startup took 73–194 seconds while test bodies took 0.01–0.03 seconds. No UI/browser/native workflow changed or was run for this headless slice; Linux/Windows execution and scale probes were not run.

## Manufacturer parts: bounded desktop review

Edit → Manufacturer part mapping… and command search share the unbound/remappable `project.manufacturer_parts.edit` action. Captured real devices and offline catalogue revisions support manual immutable source declarations, independent requirements, explicit contact-to-terminal/spare maps, unassignment retaining requirements, before/after selection and compatibility findings. Accepted unknowns remain visible and Unverified; hard mismatches block Apply. Existing catalogue bodies are read-only, and pinned devices require Make local. Current device BOM rows derive from actual occurrences once.

Raw exact drafts and closed previews remain transient bridge state. Ordered draft updates invalidate old tokens; snapshot recovery restores unfinished strings after webview reload and requires fresh preview. Native lifecycle/chooser guards, shared input IDs, project tool exclusion, protected composition input and normal atomic command history are integrated. See [ADR 0110](decisions/0110-captured-manufacturer-part-mapping.md). This is live-process recovery; durable draft recovery, catalogue copy/import/publication, cable parts, reusable-part adoption and desktop BOM file export remain extensions.

Verification on macOS/aarch64: all **48 focused Rust integration tests** passed across seven executables: twelve action/registry tests (123 actions), ten headless manufacturer tests, five new desktop manufacturer-review tests, thirteen adapter pinout/hierarchy tests and eight bridge pinout/hierarchy tests. Both workspace doctests, warning-free workspace rustdoc, final all-target workspace Clippy, dependency boundaries, Rust formatting, frontend formatting and TypeScript/Vite build passed. Both new manufacturer browser workflows and all three existing connection-label browser regressions passed against real Rust state on loopback; the final manufacturer rerun also passed after the last form-availability adjustment. Some focused browser reruns reused the just-built host while aggregate Cargo checks held the build lock. The complete `cargo xtask desktop` gate passed, including native formatting/Clippy and both native-host unit tests. Browser execution required loopback access beyond the sandbox; the first sandboxed attempt stopped before UI interaction.

`cargo xtask full` and `cargo xtask ui` were invoked but remain **incomplete aggregate gates**. After correcting an identity-helper item-order lint, the final full run passed formatting, dependency boundaries and all-target Clippy; its aggregate test phase was bounded during compilation. The UI aggregate was bounded after 23 passing Rust tests across 7 executables, before its full browser phase. These are not aggregate pass claims. Focused fresh executable startup took 88–292 seconds while test bodies took 0.00–0.22 seconds on this host. Linux/Windows native execution and native interaction automation remain pending; no scale probe was run for this slice.

## Cable parts: headless semantics

Immutable cable declarations and typed part-local cores share the exact manufacturer reference namespace. Independent actual-core requirements, total core bijections (including real spare conductors), exact role/rating/nominal-area checks and complete pair/screen coverage comparison are implemented. Unknowns require acknowledgement and stay visible. Cable replacement/removal/membership, construction and real nominal-area edits guard selections; physical marks, colours, actual ends, bonds and geometry are preserved.

Closed previews and normal commands retain exact rollback/undo and original revisions. Pinned cables require Make local, preserve ancestry and reject repinning local part state. Source publication rejects cable part data until materialization/adoption supports it. Project v30 is strict; electrical body v8/library v6 remain unchanged. Actual-assembly BOM and current/historical inventory/core-mapping CSV retain empty cables and free-ended spares; counts are assemblies, not purchase lengths. Device BOM behavior remains unchanged. See [contract](manufacturer-parts.md#cable-parts-headless-core) and [ADR 0111](decisions/0111-explicit-cable-part-core-mapping.md).

Reusable-part adoption, physical marking/colour/material declarations, cable lengths/procurement and catalogue distribution remain incomplete. No manufacturer catalogue or engineering certification is provided.

Verification on macOS/aarch64: all **72 focused integration tests** passed across eight executables: twelve new cable-part/storage tests, ten existing device-part tests, three physical-conductor tests, eight cable-construction tests, nine captured cable-review tests, eighteen adoption tests and twelve reusable-persistence tests. Coverage includes asymmetric explicit mappings, real free-ended spares, duplicate-coverage screen layers, hard role/rating/area/construction failures, retained unknowns, guarded physical/membership edits, exact rollback/checkpoints/undo, pinned ownership/ancestry, strict v30 and cross-catalogue identity rejection, maximum exact integers, empty-assembly reporting and stale current-value exports. The twelve cable-part/storage tests were rerun successfully after adding exact source revisions to every mapped-core CSV row.

Workspace all-target Clippy with warnings denied, final adapter library/targeted-test Clippy, final formatting, dependency boundaries, both workspace doctests and warning-free workspace rustdoc passed; adapter rustdoc was also refreshed after the final CSV documentation change. The available native desktop host passed an offline/locked all-target compile check. `cargo xtask full` was invoked and passed its formatting/boundary/Clippy stages, but its aggregate test phase was bounded during slow compilation and remains incomplete. Focused executable startup took 62–264 seconds while test bodies took 0.01–0.07 seconds; the final cable CSV rerun took 51–74 seconds to start and 0.01–0.02 seconds in test bodies. No frontend/bridge DTO or UI workflow changed, so browser/native interaction workflows were not run. Linux/Windows execution and scale probes remain unrun for this headless slice.

## Cable parts: bounded desktop authoring

Edit → Cable part mapping… and command search share an unbound/remappable registered action. Captured source creation/selection, independent real-core requirements, exact decimal area entry, explicit source pairing/screen coverage and total real-core mapping are implemented. Actual physical fields, ends, construction/bonds and geometry remain untouched. Read-only catalogue bodies, pinned Make local restrictions, before/after selection, hard incompatibilities and acknowledged-but-visible unknowns are integrated. Current cable BOM includes empty and spare-bearing assemblies. Unassignment retains requirements; explicit clearing of both state components enables later regrouping without removing any physical object or source body.

Device/cable reviews share a strict transient protocol while retaining distinct payloads. Queued draft invalidation, exact live-process reload recovery, protected composition, native lifecycle/chooser guards, input replay checks, tool exclusion and exact command undo/save/reopen are integrated. Source-group references survive core deletion as invalid references rather than silently retargeting, and real display labels are qualified when needed. Project v30/body v8/library v6 remain unchanged. Reusable adoption, durable recovery, catalogue copy/import/publication, richer physical declarations, purchasing and desktop BOM file export remain extensions. See [ADR 0112](decisions/0112-captured-cable-part-authoring.md).

Verification on **2026-11-19, macOS/aarch64**: all **27 final focused Rust tests** passed: seven cable-part bridge tests, five manufacturer-part regressions, three cable-construction regressions and twelve action-registry/router tests (124 actions). Coverage includes explicit spare-bearing maps, hard rating/area/pair/screen mismatches, acknowledged unknowns, exact draft recovery, stale/replaced/replayed requests, pinned ownership, clearing selection/requirements, physical mark/colour projection, ambiguous display labels and exact undo/save/reopen. All **five final real Rust-backed Chromium workflows** passed: three cable workflows and two manufacturer regressions, including deleted-core group references, exact decimal/integer input, composition protection and retained invalid drafts.

Workspace all-target Clippy, final bridge library/test Clippy, dependency boundaries, Rust/frontend formatting, TypeScript/Vite build, both workspace doctests and warning-free workspace rustdoc passed. The final complete `cargo xtask desktop` gate passed, including separate native-host formatting/Clippy and both native tests. Project/body/library versions remain 30/8/6.

Required `cargo xtask full` and `cargo xtask ui` runs remain **incomplete aggregate gates**. Full passed formatting, dependency boundaries and all-target Clippy, then was stopped during aggregate test compilation. UI completed **13 bridge executables (47 tests)** without failures before stopping ahead of its browser stage. Both task-owned aggregate process groups were bounded after prolonged compilation/executable-startup delays; their remaining behavior is unverified. Focused browser execution used authorized loopback access and a bounded 300-second host-startup allowance. No physical native interaction automation, Linux/Windows execution, packaging or scale acceptance is claimed for this slice.


## Manufacturer parts: reusable electrical state

Headless reusable sources now carry both immutable part catalogues and independent device/cable requirements and selections. Materialization remaps only real electrical identities; exact manufacturer revisions, part-local identities, spare contacts, real spare conductors, construction and acknowledgement intent are retained. Pins compare exact source state, Make local preserves ancestry, and source-only part changes appear in revision review. Explicit adoption updates one pin atomically. Its localized inverse restores prior state and removes only newly introduced catalogue entries; preexisting bodies and other pins remain unchanged.

Part identity conflicts across root, bundled and shared-library bodies reject before insertion/publication. Reports count placed equipment/assemblies only; part data participates in expansion limits. Strict project v31/body v9/library v7 support this content, with earlier compatible envelopes retained for older and local-only content. Desktop adoption review, local-variant merge and standalone catalogue workflows remain extensions. See [ADR 0113](decisions/0113-reusable-electrical-part-state.md). Verification on **2026-11-19, macOS/aarch64**: all **123 focused Rust tests across 13 integration executables** passed: ten new reusable-part tests, eighteen adoption tests, twelve reusable-persistence tests, ten device-part tests, nine cable-part tests, three cable-part storage tests, eight cable-construction tests, eight connection-label tests, eleven fixed-link tests, seven installed-bridge tests, nine junction tests, five hierarchy-drawing tests and thirteen shared-library tests. Coverage includes independent asymmetric occurrence maps/spares, part-only changes, requirements-only and acknowledged unknown states, source-member removal, exact catalogue/number/history rollback and undo/redo, stale pins, Make local/repinning, strict offline storage and immutable cross-body/cross-kind reference conflicts.

Earlier attempts exposed a missing role in a new fixture contact, a command-batch test using an array, and obsolete future-version assertions now naming supported schemas. These were corrected before the final focused passes; old canonical content still retains its earlier envelopes. The new and changed schema tests use unsupported project v32/body v10/library v8 where appropriate.

Workspace all-target compilation, Rust formatting, dependency boundaries, final workspace library and targeted-test Clippy with warnings denied, both workspace doctests and warning-free workspace rustdoc passed. The native desktop gate passed frontend formatting/build and separate native-host formatting/all-target Clippy/two unit tests. Focused tests/documentation reused the native target directory to avoid the root build lock; they still ran the real offline/locked workspace crates.

The required `cargo xtask full` run remains **incomplete**: boundaries/formatting passed, but the prolonged aggregate was bounded during workspace all-target Clippy, before aggregate tests. No full all-target Clippy/runtime pass is claimed. Browser/UI workflows were not changed or rerun for this headless slice; native interaction automation, Linux/Windows execution and scale probes remain unrun.


## Captured desktop subsystem adoption

Edit → Review subsystem revision… and command search share one unbound/remappable action (registry inventory 125). Captured exact bundled choices, labelled local ancestry, source electrical/catalogue/requirements/map differences and candidate occurrence observations are implemented. Conflicts retain source differences without an accepted token. Closed proposals retain their original revision and exact allocated mapping; Apply does not re-query sources or generate identities. One normal transaction retains exact undo/catalogue/number behavior and other pins stay unchanged.

Queued draft invalidation, submitted-choice live reload recovery, native lifecycle/chooser guards, tool exclusion, strict requests, replay protection, IME suppression and matching cancellation are integrated. Project v31/body v9/library v7 remain unchanged. Shared catalogue import/publication/placement, local merge, conflict resolution and multi-occurrence desktop adoption remain extensions. See [ADR 0114](decisions/0114-captured-subsystem-revision-review.md).


Verification on **2026-11-20, macOS/aarch64**: all **34 focused Rust tests across five executables** passed: five new subsystem review/closed-preview tests, twelve action-registry/router tests, seven cable-part reviews, five manufacturer-part reviews and five template-adoption regressions. Coverage includes part-only adoption, explicit spare maps, other pins, exact undo/save/reopen, captured fresh identities, equal-content undo staleness, retained invalid drafts, foreign/replaced/replayed requests, native dirty/chooser and cross-tool guards, local ancestry and external-interface conflicts with retained source differences. The final five-test run also guards source role text against falsely labelling explicit supported roles unknown.

All **eight focused real Rust-backed Chromium workflows** passed: three new subsystem adoption workflows and five manufacturer/cable mapping regressions. The final adoption rerun passed after the source-role text correction. They cover bundled choices, explicit preview/apply, exact one-step history/offline restart, retained choices with fresh-preview recovery, IME protection, changed-choice token invalidation, blocked lost exposure and read-only local variants. An initial test menu selector was corrected before the passing runs. Loopback execution used authorized access and the existing bounded startup-only 300-second allowance; editor timeouts were unchanged.

Final workspace library Clippy and bridge/application targeted-test Clippy with warnings denied, Rust/frontend formatting, TypeScript/Vite build, both workspace doctests, warning-free workspace rustdoc and local documentation-link checks passed. The final complete `cargo xtask desktop` gate passed frontend checks and separate native-host formatting/all-target Clippy/two Rust tests. Some focused builds/tests/docs used the existing native target directory to avoid root build-lock contention; these still use the real offline/locked workspace crates.

`cargo xtask full` and `cargo xtask ui` were invoked but remain **incomplete aggregate gates**. Full passed boundaries/formatting, then was stopped while awaiting the all-target Clippy build lock; UI was stopped during bridge test compilation before aggregate runtime/browser execution. The task-owned aggregate groups were bounded to release the shared lock for focused browser verification. No completed workspace all-target Clippy or full aggregate runtime pass is claimed. No physical native interaction automation, packaging, Linux/Windows execution or scale acceptance is claimed for this slice.


## Drawing Arrange ribbon pins

The first UI1 group is implemented: Drawing → Arrange has a complete command dropdown, independent pin/unpin controls, ordered pins and explicit reset. Defaults are Move/Rotate/Mirror. Four reserved slots retain shared editor geometry; extra saved pins remain in the dropdown, and an unpinned group stays accessible. The registered unbound Customize drawing ribbon action is available through View/search (registry inventory 126). Template/symbol customization and wider UI reorganization remain pending.

Versioned local workspace preferences validate atomically, retain other groups and unknown action references, preserve malformed/future stored data until explicit reset, and report session-only writes. Pinning/ordering/reset do not mutate the document or complete pending text. Top-level menu headings now preserve field drafts until an explicit command is selected. Shared descriptions, shortcuts, disabled reasons, IME/repeat handling and focus restoration are integrated. Delete/Close are distinct checked SVG icons. Project/body/library versions remain 31/9/7. See [ADR 0115](decisions/0115-drawing-arrange-ribbon-pins.md).

Verification on **2026-11-20, macOS/aarch64**: all **14 focused Rust tests** passed (twelve action-contract tests and two inspector-draft tests), together with **12 real Rust-backed Chromium workflows** covering the five new ribbon workflows and seven editor regressions. Coverage includes persisted pin order/overflow/reset, empty selection, actual Move and exact Undo, pending fields, IME, narrow layouts, unknown references, invalid/future preferences, storage failures and distinct checked icons. A final isolated icon workflow passed after hardening rejection of inherited object-property names. An initial pending-field failure exposed menu-heading focus completion; the corrected behavior passed the final runs.

Targeted application/bridge Clippy with warnings denied, Rust/frontend formatting, TypeScript/Vite production build, both workspace doctests and warning-free workspace rustdoc passed. `cargo xtask desktop` passed frontend checks and separate native-host formatting/all-target Clippy/two unit tests. Final frontend formatting/build passed again after the last icon refinement. Focused Rust verification reused the native target directory to avoid root Cargo contention.

`cargo xtask full` and `cargo xtask ui` were invoked but remain **incomplete aggregate gates**. Full passed boundaries/formatting and was bounded during all-target Clippy compilation; UI was bounded while waiting for Cargo before its runner started. Only task-owned aggregate process groups were stopped to release contention for focused checks. No full aggregate runtime/all-target Clippy pass, native interaction automation, packaging, Linux/Windows execution or scale acceptance is claimed.


## Electrical and Review ribbon groups

Electrical now groups Devices, Wiring, Connections, Cables, Hierarchy and Parts; Review groups Inspect, Export CSV and Revision updates. All nine groups reuse complete dropdowns, independent saved pin ordering/reset and readable availability/shortcut/help controls. Labels, numbering, route editing and six existing CSV formats remain reachable beyond the defaults. Cables opens its existing core/spare/construction workflow; revision entries retain explicit captured reviews. These are working registered operations, not new catalogue, manufacturer BOM or publication capabilities.

Distinct shared SVGs identify electrical and delivery operations. Tab activation uses stable definition IDs, and the last sheet ribbon choice returns after a definition-editor visit. Pins and navigation remain workspace state; document versions stay 31/9/7 and the action inventory stays 126. Existing menus and Drawing entry points remain during migration. Library cleanup, wider editor customization, pane presets, context actions and missing headless integrations remain pending. See [ADR 0116](decisions/0116-electrical-and-review-ribbons.md).

Verification on **2026-11-20, macOS/aarch64**: all **13 final real Rust-backed Chromium workflows** passed. These cover the three new engineering ribbon workflows, four Arrange workflows, checked icons, workspace tab/history behavior, narrow sheet/template geometry, retained symbol sessions and symbol revision adoption. Electrical/Review default captions fit without clipping at 960 × 640, and switching/pinning preserves canvas bounds, pending properties and the document revision. Seven existing electrical review dialogs opened through the new ribbon without committing; independent group resets retained other saved choices. An initial test reloaded before asynchronous field reversion completed; awaiting the acknowledged revert resolved the subsequent setup failures before the final pass. Existing hidden-menu test selectors now distinguish legacy management menus from new group menus.

Frontend formatting, TypeScript/Vite production build, local documentation links and whitespace checks passed. `cargo xtask desktop` passed frontend checks plus native-host formatting/all-target Clippy/two unit tests; final frontend checks passed again after the shared width refinement. `cargo xtask full` passed dependency boundaries, Rust formatting and warning-denied workspace all-target Clippy, and compiled all workspace test targets successfully.

The full and UI aggregate runtime gates remain **incomplete**. After approximately thirteen minutes (full) and eleven minutes (UI, including the build-lock wait), task-owned process groups were bounded during workspace/bridge runtime execution because newly built test executables had prolonged host startup. Every completed test executable passed; no complete aggregate runtime/browser pass is claimed. The final focused browser suite ran separately to completion. Workspace doctests/rustdoc were not reached by this aggregate run. Native interaction automation, packaging, Linux/Windows execution and scale probes remain unrun for this frontend slice.


## Remembered workspace layouts and Library access

View/search now expose registered Drafting, Inspecting and Reset workspace layout actions, shared by sheet/template/symbol editors. Drafting opens the explorer and collapses Properties; Inspecting opens both. First-run behavior stays Inspecting. Header/rail toggles and explicit Properties navigation also persist their resulting choice. Selection alone does not choose a layout, and no automatic narrow-window collapse is introduced. Existing mounted fields, camera behavior and document history remain owned by their editors.

Strict local layout preferences retain unsupported stored bytes until explicit reset, allow session changes without overwriting invalid data, and explain storage failures in View. Sheet property drafts survive layout changes; template/symbol pending fields, gestures and composition retain their guards. The action inventory is 129; project/body/library schemas remain 31/9/7. Library contains only working Symbols/Templates controls and points project mapping to Electrical → Parts. Catalogue placeholders were removed from that ribbon. See [ADR 0117](decisions/0117-remembered-workspace-layouts.md).

Verification on **2026-11-20, macOS/aarch64**: all **16 focused Rust tests across three executables** passed (thirteen registry/router tests, two inspector-draft tests and one cross-editor layout test), together with **nine final real Rust-backed Chromium workflows**. Coverage includes saved presets/manual toggles/reload/reset, independent document revision/history, preserved pending fields, IME/definition guards, expanded canvas space at 960 × 640, camera round trips, malformed/future/mistyped preferences and failed writes, Library access and engineering ribbon regressions. An initial test incorrectly tried to close an unpublished symbol fixture; using its explicit Discard operation resolved the cleanup failure and cascading setup failures. A needless test borrow was corrected before the final warning-denied Clippy pass.

Targeted application/bridge test Clippy, Rust/frontend formatting, TypeScript/Vite build, both workspace doctests and warning-free workspace rustdoc passed. The desktop profile passed frontend checks and native-host formatting/all-target Clippy/two tests through the compiled `target/debug/xtask desktop` runner after the `cargo xtask desktop` wrapper waited on the root Cargo lock. The browser harness now honors `CARGO_TARGET_DIR`; the final browser/Clippy/documentation checks reused the native target cache and exercised real current Rust state.

`cargo xtask full` and `cargo xtask ui` were invoked but remained **incomplete**, waiting on the unrelated editor Cargo check before their runners started. Only this task's waiting aggregate groups were stopped; the editor check was left untouched. No workspace all-target Clippy or full aggregate runtime/browser pass is claimed for this slice. Native interaction automation, packaging, Linux/Windows execution and scale probes remain unrun.


## Registry-backed command discovery

Search now uses registry descriptions, categories and keywords alongside labels, IDs and actual ribbon/menu locations. Unicode/case/whitespace normalization and multiword matching rank exact names/IDs ahead of broader matches, with deterministic ties. Results show shortcuts, descriptions, locations and readable unavailable reasons. Shared menu definitions drive both rendering and search locations; the owning template/symbol ribbon takes precedence for shared commands. Inactive definition commands are no longer incorrectly labelled planned merely because the drawing projection cannot run them.

Local Down/Up browsing, Enter activation, empty-result feedback and repeat/IME guards preserve native text ownership. An unavailable top result never falls through to another operation. Filtering and browsing retain the original editor, targets and revision; actual execution uses the normal dispatcher and exact document history. Registry inventory stays 129 and project/body/library versions stay 31/9/7. See [ADR 0118](decisions/0118-command-discovery.md).

Verification on **2026-11-20, macOS/aarch64**: the new Rust bridge regression passed, comparing every action's label/description/category/keywords against the real registry, retaining an identical snapshot and checking inactive symbol scope. All **14 final real Rust-backed Chromium workflows** passed: three discovery workflows and eleven existing ribbon, distribution, defaults, unit/cell/template, remembered-layout and editor-return regressions. Coverage includes keyword-only BOM lookup, description/location multiword queries, Unicode compatibility normalization, empty/unavailable Enter, visible reasons, definition context locations, arrow navigation, IME/native repeats, captured Move and exact Undo. Initial broad text selectors matched newly visible descriptions; stable action-ID selectors resolved those test ambiguities. The complete defaults setup was included before the final passes. Visual inspection confirmed readable results at 960 × 640.

Final workspace all-target Clippy with warnings denied, Rust/frontend formatting, TypeScript/Vite build, native desktop gate (including both native Rust tests) and local documentation-link checks passed. The final browser/Clippy/desktop runs used the existing native Cargo target cache. `cargo xtask full` passed dependency boundaries, formatting and all-target Clippy before being bounded during aggregate workspace test compilation; `cargo xtask ui` was bounded during bridge test compilation before aggregate runtime/browser execution. Full/UI aggregate runtime gates therefore remain **incomplete**; no full aggregate pass is claimed. Workspace doctests/rustdoc were not reached in this aggregate run. Native interaction automation, packaging, Linux/Windows execution and scale probes remain unrun for this slice.


## File menu and visible search

The duplicate File ribbon is removed. File now owns New/Open/Save, project properties, new-sheet requests and company/contact profiles; Quick access retains Open/Save/Undo/Redo. Former cables, reports and drawing-settings entries remain in Electrical, Review and Drawing More/Edit. A labelled Search commands button in the application header shows the effective registry shortcut and replaces the permanent scroll banner. The deleted File ribbon also removes its inactive Git placeholder; ribbon metadata no longer carries planned-command scaffolding.

Remaining/contextual tabs use the same stable IDs and keyboard navigation. Opening File/search preserves pending sheet fields; actual lifecycle/settings commands retain their existing validation, captured revisions, cancellation and exact history. The 96 px ribbon, pane tracks and camera stay unchanged. Registry inventory remains 129 and schemas remain 31/9/7. See [ADR 0119](decisions/0119-file-menu-and-search-access.md).

Verification on **2026-11-20, macOS/aarch64**: all **16 focused real Rust-backed Chromium workflows** passed. Coverage includes canonical File access and absent duplicate/placeholder controls, preserved pending fields and canvas bounds, search visibility/effective shortcut at 960 px, ribbon keyboard navigation/history, metadata/profile edits and saved history, New project cancellation/dirty-save/untitled chooser failure/stale revision, definition search, remembered layouts and preference recovery. Tests use the real menu/shared Quick access rather than the removed ribbon; no hidden compatibility tab remains. Visual inspection confirmed the new tab row and visible search. Frontend formatting/build and the native desktop gate (including both host Rust tests) passed.

`cargo xtask full` passed dependency boundaries, Rust formatting and warning-denied workspace all-target Clippy, compiled the workspace targets and entered runtime tests. `cargo xtask ui` compiled its bridge tests and entered runtime execution. Both task-owned aggregates were bounded after approximately six minutes as individual executable startup became prolonged; every completed executable passed, but neither full aggregate runtime/browser gate completed. The full run used the native target cache, and the separate focused browser suite completed against the real current Rust host. Workspace doctests/rustdoc were not reached by this aggregate run. Native interaction automation, packaging, Linux/Windows execution and scale probes remain unrun for this frontend-only slice.


## Compact workbench visual exploration

The supplied SolidCraft dialog/preferences references now inform a proposed shared visual system in the [UI integration plan](ui-integration-plan.md#visual-direction-compact-workbench). It covers compact aligned dialogs, readable semantic ribbon icons, denser structured trees, shared light/dark/System surfaces and categorized/searchable preferences. Small fixed alternatives use visible segmented or visual choices; long/dynamic lists retain searchable choosers. Preference scope, exact units, ownership and project drawing appearance remain explicit.

An interactive concept compares floating and docked tools and includes local theme/density/category/search/units/grid interactions. It is a design exploration, not installed application behavior or an implemented preferences controller. Production application code, authoritative documents, commands and schemas were not changed for this exploration. The plan separates visual-token rollout, real preference integration and optional tool rehosting.

Local Chromium inspection on **2026-11-20, macOS/aarch64** checked both tool layouts, light/dark presentation, keyboard selection, category/search/empty results, units conversion feedback and segmented option selection. The final concept ribbon measured 93 CSS px; Compact/Comfortable numeric controls measured 32/36 px. At a 320 px content width neither the concept nor preferences introduced horizontal overflow. No runtime page errors were observed. Fragment format/size, document links and whitespace checks passed. These prototype checks do not establish actual application persistence, engine edits, native webview input or production accessibility; application/Rust gates were not rerun for this documentation/local-concept-only change.


## Appearance foundations and segmented choices

The first production visual foundation now provides View/search → Appearance preferences, semantic light/dark surfaces and Compact/Comfortable control/tree tokens. Native segmented radio groups expose System/Light/Dark and density as visible choices. Live previews preserve drawing content and sheet drafts; Cancel/Escape restores the latest applied baseline, Apply saves and remains open, and OK applies/closes. Reset stages defaults until applied. The strict versioned local store retains unsupported saved data until explicit reset/apply, reports session-only writes, follows system appearance and synchronizes committed choices to other windows without replacing an open local preview.

The existing grid dialog now uses compact aligned rows, shared header/footer and native Dots/Lines radios at a bounded 380 px width. Visibility/snapping stay independent, exact spacing and invalid drafts retain their existing validation, and drawing/template/symbol contexts retain separate grid state. Shared inspector labels, fields and row padding use the same foundation. Authoritative scene/paper colours and project styles remain separate from chrome. Wider ribbon/object-icon redesign, preference category/search navigation and floating tool rehosting remain pending. Registry inventory is 130; schemas stay 31/9/7. See [ADR 0120](decisions/0120-appearance-foundations-and-segmented-choices.md).

Verification on **2026-11-20, macOS/aarch64**: all **16 focused Rust tests** passed (thirteen registry/router tests, two pending-inspector tests and one cross-editor workspace request test), including the new appearance action's availability, active-tool rejection and unchanged drawing/definition state. All **12 final real Rust-backed Chromium workflows** passed: four appearance/grid workflows and eight existing workspace/grid regressions. They cover preview/cancel/apply baselines, reset staging, exact corrupt/future bytes, failed writes, reload/System changes, cross-window committed updates with a retained local preview, unchanged pending fields/scene/geometry, native radio Space/arrow keys, invalid spacing and the compact dialog width. An initial cross-window test used a Playwright-owned single-page context; explicit shared-context setup resolved that fixture failure. Visual inspection also exposed and corrected a CSS precedence issue before the final width regression passed.

Final warning-denied workspace all-target Clippy, Rust/frontend formatting, TypeScript/Vite build, both workspace doctests, warning-free workspace rustdoc, native desktop gate (both host Rust tests) and local documentation-link checks passed. `cargo xtask full` passed boundaries/formatting/all-target Clippy before being bounded during workspace test compilation; `cargo xtask ui` was bounded during bridge test compilation. Both aggregate runtime gates remain incomplete; no full aggregate/browser pass is claimed. Focused verification reused the native target cache. Native interaction automation, packaging, Linux/Windows execution and scale probes remain unrun for this slice.

## Workbench icons and aligned explorer rows

The first production workbench rollout gives Drawing/Template/Symbol primitive
commands distinct line, path, rectangle, ellipse and picture glyphs. Ribbon icons
are 20 px with 11 px captions inside the existing 96 px shell and reserved group
tracks. Electrical/page explorers use semantic SVGs, consistently aligned 16 px
hierarchy steps, theme-aware selected glyphs and shared 28/32 px row heights for
objects, sheets and page disclosures. Long names retain ellipsis and full titles;
native focus/disclosure, electrical selection and page identities keep their
existing behavior. Saved pins, layouts, action identities and schemas are unchanged.
Definition/catalogue tree presentation, wider headers/menus and larger vertical
ribbon commands remain follow-ups. See [ADR 0121](decisions/0121-workbench-icons-and-tree-rows.md).

The first complete UI run exposed a stale template test expecting Drawing instead
of the remembered Library tab, and a screen-bond test assuming creation order
instead of persisted identity order. The tests now assert remembered navigation
and the complete reopened end/terminal mappings. The new tree test waits for
explorer switching to finish before exercising native disclosure and selection.

Verification on **2026-11-20, macOS/aarch64**: `cargo xtask full` passed in full,
including workspace boundaries, formatting, all-target Clippy/tests, doctests and
warning-free rustdoc. The desktop gate passed both native Rust tests and frontend
format/build checks. The final `cargo xtask ui` gate passed all bridge tests,
frontend format/build checks and all **185 real Rust-backed Chromium workflows**.
The focused workbench regression passed light/Compact and dark/Comfortable caption
fit, hierarchy alignment, native keyboard selection/disclosure, selected-icon
contrast and stable canvas bounds at 960 × 640. Actual application screenshots
were inspected. Documentation links and whitespace checks passed. Native
interaction automation, packaging, Linux/Windows execution and scale probes were
not run for this presentation slice.

## Definition and catalogue tree presentation

Template structure, symbol artwork/pins and catalogue navigation now share the
compact workbench's semantic glyphs, 28/32 px row heights and theme-aware selection.
Template rows project paper, whole-table, cell-group and artwork selection;
symbol rows project identified artwork and local pins, including multiple
selection. Native row keyboard activation preserves the existing edit guards,
and symbol navigator refresh restores focus by stable identity when focus began
there. Long literal cell/pin names use ellipsis and complete titles. Symbol
navigator rendering is extracted from the editor controller.

Catalogue sources/categories, definitions and exact revisions use distinct glyphs.
Explicit summary labels exclude decorative disclosure characters from accessible
names. Deep hierarchy rows scroll within the existing sidebar, with readable row
minimums and reserved revision/recommendation text. Search, publication, pending
field guards and exact revision choice retain their existing owners. No action,
schema, preference or publication/history contract changes. Wider header/menu
styling and preference navigation remain pending. See
[ADR 0122](decisions/0122-definition-and-catalogue-tree-presentation.md).

Verification on **2026-11-20, macOS/aarch64**: the full Rust and native desktop gates
passed. Focused real Rust-backed browser checks passed template contextual
selection, symbol geometry/history, catalogue publication and revision selection,
the 320-definition/640-revision deep-category fixture, and three new presentation
workflows. These cover long literal names, exact undo, native keyboard focus and
multiple selection, dark/Comfortable rows, stable pane geometry and readable
recommendation text. Initial catalogue checks exposed decorative disclosure text
in accessible names; explicit summary labels corrected this before the focused
checks passed. Actual template, symbol and catalogue screenshots were inspected.
The final `cargo xtask ui` gate passed all bridge tests, frontend formatting/build
checks and all **188 real Rust-backed Chromium workflows**. Documentation links
and whitespace checks passed. Native interaction automation, packaging,
Linux/Windows execution and scale probes remain unrun.

## Shared headers and bounded menus

Shared pane headers retain their 35 px tracks with readable titles/tags and SVG
collapse controls; editor tabs use the same close glyph as other command surfaces.
Main menus and project/symbol context menus share icon/label/shortcut/check columns.
Glyphs reuse ribbon metadata with explicit workspace glyphs, while effective
shortcuts, availability and disabled reasons still come from registry projections.
Command names and existing action dispatch/captured context behavior are retained.

Long main menus scroll inside the viewport in both densities. Local Down/Up,
Home/End and Left/Right navigation skips disabled entries; Escape closes and
returns focus to the summary. Sibling menus and outside pointer/focus departure
dismiss cleanly. Composition/modified keys and repeated native Enter/Space are
protected. Menu navigation preserves pending inspector text and document history.
Shell/pane/ribbon bounds, saved layouts, action inventory (130) and schemas
(31/9/7) are unchanged. Navigable preferences and larger ribbon layouts remain
separate follow-ups. See [ADR 0123](decisions/0123-shared-headers-and-bounded-menus.md).

Verification on **2026-11-20, macOS/aarch64**: `cargo xtask full` and
`cargo xtask desktop` passed, including the native host's two Rust tests. All
eight focused real Rust-backed Chromium workflows passed: menu bounds/keyboard/
shortcuts, pending fields/composition/repeats, dark Comfortable headers/checks,
pane collapse/restore, page dragging/guards, captured symbol context and canonical
File access. An initial dismissal handler checked `activeElement` during an
unfinished native focus transition and could hide an entry before its click;
destination-aware focus handling fixed the reproducer. The pending-field fixture
also now waits for asynchronous revert completion before closing its page.
Actual light/Compact and dark/Comfortable screenshots were inspected. The final
`cargo xtask ui` gate passed all bridge tests, frontend formatting/build checks
and all **191 real Rust-backed Chromium workflows**. Documentation links and
whitespace checks passed. Native interaction automation, packaging, Linux/Windows
execution and scale probes remain unrun.

## Navigable workspace preferences

View/search → Preferences now opens real Appearance, Layout and Measurement units
pages with category navigation, page/field alias search, match highlighting and
keyboard focus into matching controls. Native radio/checkbox choices remain
visible. Primary+F focuses search; Escape clears a nonempty query before cancelling.
Unsupported shortcut/input categories are not shown. The stable
`workspace.appearance` action/request delivery and 130-action inventory are kept;
the existing registry metadata is renamed, with schemas unchanged at 31/9/7.

Appearance and shared pane layouts preview live. Units are staged until Apply;
invalid unfinished lengths reject Apply before other owners advance their saved
baselines. Apply advances changed owners only and remains open; OK closes only
after success. Cancel restores the latest applied appearance/layout, including
newer external commits, without rolling back a previous Apply. Reset affects only
the current page and remains staged until Apply/OK. Existing pane and unit pickers
retain immediate session behavior and show storage issues where applicable.

Existing appearance/layout v1 keys and the plain-string units key are retained.
Unsupported bytes survive normal choices and are replaced only through explicit
page reset/apply. Failed writes preserve session choices and report them. Layout
storage events now synchronize committed choices without replacing an open local
preview. Units retain their existing per-window runtime owner and load saved values
on reopen/reload; live cross-window unit synchronization remains separate work.
No document edits, implicit field completion or publication are introduced. See
[ADR 0124](decisions/0124-navigable-workspace-preferences.md).

Verification on **2026-11-20, macOS/aarch64**: the native desktop gate passed both
host Rust tests and frontend format/build checks. Fifteen focused real Rust-backed
browser workflows passed, covering existing appearance/layout/unit/editor behavior
and five new navigation, multi-page baseline/reset, invalid length, storage
recovery/failure and cross-window layout workflows. The numeric draft fixture uses
the actual input control and waits for revert completion; the independent browser
shell fixture reloads its peer to resynchronize the shared action input stream.
Light/search and dark/layout screenshots were inspected. `cargo xtask full`,
`cargo xtask ui` and the final `cargo xtask desktop` gate all passed. The UI gate
passed all bridge tests, frontend formatting/build checks and all **196 real
Rust-backed Chromium workflows**. Documentation links and whitespace checks passed.
Native interaction automation, packaging, Linux/Windows execution and scale probes
remain unrun for this slice.

## Native menu reliability and shared engineering review dialogs

Workspace menus now dismiss on actual outside focus arrival rather than an empty
focus-out transition. This fixes pointer targets disappearing before release/click
when a native summary blurs without its command button taking focus. Outside
pointer dismissal, Escape, sibling menus and keyboard navigation retain their
existing behavior. Native project and CSV choosers are parented to the workspace
window, retain worker-thread and dirty/revision guards, and expose waiting/cancel
status. The normal operation finally/unlock path still handles chooser failures.

A shared Preferences-style frame now gives ten engineering reviews compact
headers, aligned fields, scrollable evidence, visible validation and fixed
Cancel/Preview/Apply actions. It covers junction/splice, wire endpoints,
cables/cores, terminal bridges, numbering, manufacturer/cable mappings, subsystem
adoption, connection labels and hierarchy editing. Richer comparisons use bounded
extra width. Existing controls/listeners, captured proposals, approvals, IDs and
exact history remain unchanged. Form-based project/profile/default and specialised
catalogue/definition dialogs remain separate migrations. See
[ADR 0125](decisions/0125-native-menu-reliability-and-review-dialogs.md).

Verification on **2026-11-20, macOS/aarch64**: full Rust and desktop gates passed;
the embedded debug desktop build passed. Sixteen distinct focused real Rust-backed
browser workflows passed, including the pointer focus-gap reproducer, scrollable
long reviews, visible errors/fixed footers and existing electrical review/history
flows. Light/Compact and dark/Comfortable screenshots were inspected. The real
Tauri/WKWebView dialog smoke passed six Open outcomes (four cancellations, one
failure and one successful open) with Preferences activation after every outcome.
The fixture now waits for frontend controls to exist before retaining DOM references,
resolving an initial startup-timing failure in the smoke itself. The debug-only
picker scripting requires explicit smoke mode and a checked temporary directory;
normal app sessions and release builds use actual native choosers.

The final `cargo xtask ui` gate passed all bridge tests, frontend formatting/build
checks and all **198 real Rust-backed Chromium workflows**. Documentation links
and whitespace checks passed. Scripted chooser outcomes do not establish actual
Finder-panel presentation or cancellation.
Physical OS panel checks, Linux/Windows interaction and scale probes remain unrun.

## Shared project form dialogs (2026-11-20)

Project properties, company/contact profiles, drawing defaults and sheets/paper
now share the Preferences-style header, bounded content, visible feedback and
fixed action footer. The original controls remain inside their native form;
metadata/defaults keep native submission and multiline keyboard semantics.
Profile library Reload/Save and sheet New/Move/Remove sit beside their selectors,
while reviewed Preview/Apply and Close remain in the footer. Sheet fields and
paper preview stack on narrow windows. Existing draft, captured proposal, exact
unit, revision and undo contracts are retained. Specialised catalogue/definition
surfaces remain follow-up work. See
[ADR 0126](decisions/0126-shared-form-dialog-presentation.md).

Verification on **2026-11-20, macOS/aarch64**: `cargo xtask full`,
`cargo xtask desktop` and `cargo xtask ui` passed, including all **199 real
Rust-backed Chromium workflows**. The embedded debug desktop build and isolated
Tauri/WKWebView Open/Preferences smoke also passed; chooser outcomes remain
scripted rather than physical Finder automation. The final focused form-dialog
regression passed with Light/Compact and Dark/Comfortable at 960 × 640 plus a
480 px sheet layout. Screenshots were inspected: long content scrolls, the paper
preview remains visible when scrolled into view, feedback and actions stay in the
frame, and Cancel retains the original document. Native form association,
multiline Enter and existing exact persistence/history checks passed.
Linux/Windows interaction and scale probes remain unrun.

## Symbol placement and revision dialog presentation (2026-11-20)

Symbol placement, Save as new symbol, symbol revision adoption and template
revision adoption now use the compact shared frame. Placement retains its native
form and Enter-to-pointer behavior; exact numeric placement remains available.
Save-as-new labels name/destination and keeps failed input/source drafts. Revision
reviews retain complete current/target artwork, pin mappings, route previews,
sheet/document selections and field mappings within a wider scrolling body.
Headers, validation and actions stay visible; narrow comparisons stack and pin
tables can scroll within the evidence area. Preview captions use paper ink in
both themes. Captured proposals, explicit adoption, publication boundaries,
source restrictions and exact history retain their existing owners. See
[ADR 0127](decisions/0127-symbol-and-template-review-presentation.md).

Verification on **2026-11-20, macOS/aarch64**: `cargo xtask full`,
`cargo xtask desktop` and `cargo xtask ui` passed, including all **200 real
Rust-backed Chromium workflows**. Focused placement, save-copy, symbol/template
adoption, document inheritance and custom-field checks passed. Final focused
checks also passed for 480 px symbol mappings and template comparisons, the
240 px proposed-route preview, native Enter-to-pointer placement, visible invalid
input and cancellation without document edits. Light/Compact and Dark/Comfortable
screenshots were inspected, including corrected preview-caption contrast.
The embedded debug desktop build and isolated Tauri/WKWebView Open/Preferences
smoke passed; picker outcomes were scripted rather than physical Finder
interaction. Frontend formatting, documentation links and whitespace checks
passed. Linux/Windows interaction and scale probes remain unrun.

## Floating-style workbench surfaces (2026-11-20)

The ribbon, project browser and inspector now use inset cards with rounded
corners, light/dark shadows and consistent gaps over the canvas surround. Ribbon
tabs use compact selection pills; the center document strip and canvas corners
share the surface treatment. All real editors retain the existing shell tracks,
mounted controls and collapse rails. The ribbon remains 96 px high; its top inset
and workspace gutters are reserved explicitly. This provides the requested
floating appearance with anchored panels; free dragging, pane resizing and
floating tool hosts remain later work. See
[ADR 0128](decisions/0128-floating-workbench-surfaces.md).

Verification on **2026-11-20, macOS/aarch64**: `cargo xtask full`,
`cargo xtask desktop` and `cargo xtask ui` passed, including all **201 real
Rust-backed Chromium workflows**. Focused checks passed for shared headers,
pending-field collapse/restore, retained editor tabs/cameras, ribbon navigation
and themed workbench geometry. The new regression covers actual gutter hit
testing/clicks, unchanged selection/document state, inspector focus, keyboard
collapse rails and dropdown bounds at 1360 × 880 and 960 × 640 in Light/Compact
and Dark/Comfortable. Screenshots were inspected. The embedded debug desktop
build and isolated Tauri/WKWebView Open/Preferences smoke passed; chooser outcomes
were scripted rather than physical Finder interaction. Frontend formatting,
documentation links and whitespace checks passed. Linux/Windows interaction and
scale probes remain unrun.


## Interface palettes and bottom editor pills (2026-11-21)

Preferences → Appearance now separates Verdant/Harbour/Kiln palette choice from
Light/Dark/System and density. Shared chrome colours live in `themes.css`, with
layout tokens retained separately. Sheet/template/symbol pills use blue/violet/
amber identity cues and distinct glyphs; the active definition ribbon repeats
its colour. The one shared editor strip now sits below the center with rounded
pills, existing close/overflow/reorder/keyboard handlers and retained editor
owners. Its fixed 40 px track keeps both densities stable. Paper/document ink,
project history, action inventory and schemas are unchanged.

Legacy appearance v1 loads without rewriting bytes; changed Apply/OK writes v2
with a palette under the existing key. Unsupported saved content is retained
until explicit Reset/Apply. Existing preview baselines, external commits and
failed-write handling retain their owners. See the
[theme analysis and extension guide](interface-themes.md) and
[ADR 0129](decisions/0129-interface-palettes-and-bottom-editor-pills.md).
SolidCraft's styling method was reviewed; no restricted UI/theme material was
imported and no maintainer permission was requested.

Verification on **2026-11-21, macOS/aarch64**: six offline palette contrast checks
and four isolated appearance-store lifecycle tests passed. They exposed insufficient muted-label contrast in the initial light
palettes, which was corrected. Frontend formatting and TypeScript/Vite build
passed. Browser regressions were added for six appearances at two viewport sizes,
legacy migration, applied/cancelled palettes, unknown saved palettes and bottom
pill geometry. Focused real Rust-backed runs could not start: the sandbox denied
the host's loopback bind (`Operation not permitted`). No permission escalation
was requested. Browser execution and screenshot inspection are **unverified**.
The desktop gate passed via the compiled `xtask desktop` runner, including
native formatting/all-target Clippy and both host Rust tests. The aggregate
`cargo xtask full` run passed dependency boundaries and Rust formatting, then
was bounded during workspace all-target Clippy compilation; `cargo xtask ui`
was bounded while waiting on that build lock. Neither aggregate gate passed.
The queued duplicate desktop invocation was stopped after the direct desktop
gate completed. Physical native
interaction, packaging, Linux/Windows and scale checks remain unrun.


## Neutral surfaces with saturated accents (2026-11-21)

Appearance adds Cobalt and Tangerine alongside the existing palettes. Both use
achromatic grey panels, fields, ribbon, canvas surround, borders and hover
surfaces, with saturated blue/orange focus and primary-action colours. Selection
tints remain local to selected controls. Each palette has light and dark modes;
Tangerine dark uses dark text on its bright orange primary buttons to preserve
contrast. Existing editor identity colours remain independent.

Verification on **2026-11-21, macOS/aarch64**: all **15 offline checks** passed,
including all ten palette/mode contrast combinations, neutral structural
surfaces, saturated accents and saved/reopened palette identities. Frontend
formatting, TypeScript/Vite build and the desktop gate passed, including both
native-host Rust tests. The browser appearance matrix now includes the two new
palettes. Browser/screenshot checks remain unverified under the previously
observed loopback sandbox restriction; no permission escalation was requested.
The full/UI aggregate gates were not rerun for this palette-only follow-up;
the earlier incomplete aggregate results remain recorded above. Native visual
interaction, Linux/Windows and scale checks remain unrun.


## Vivid selections with paired foregrounds (2026-11-21)

Teal and Tomato join the neutral-surface palettes; Tangerine now uses a bright
orange selection/primary fill, and Cobalt uses a stronger blue. All seven palette
families use saturated selection fills. Every dark variant pairs the fill with
dark selection text. Light variants explicitly pair white/dark text with their
fill; focus/outline ink stays independently readable against light fields.

A shared chrome selection stylesheet applies the pair to ribbon/context tabs,
active tools, explorer modes/rows, preferences navigation, toggles, library rows,
menus and editor pills. Selected icon/metadata colours yield to selection ink;
hover preserves the selected fill. Property badges and pressed font/grid controls
also receive the paired text. Unselected semantic glyph colours and authored
SVG drawing data keep their existing owners. Palette storage remains version 2.

Verification on **2026-11-21, macOS/aarch64**: **19 focused offline checks** passed,
covering all fourteen contrast combinations, saturated selections, dark selection
ink, neutral structural surfaces and saved/reopened palette choices. Frontend
formatting, TypeScript/Vite build and the desktop gate passed, including both
host Rust tests. The real-state browser matrix now checks selected row/tool/tab/
pill icon colours and retained hover fills. Browser execution remains unverified:
even a host-free Chromium launch was rejected by the sandbox's macOS Mach-port
permission restriction. No escalation was requested. Full/UI aggregate gates
were not rerun for this frontend follow-up; earlier incomplete aggregate results
remain recorded above. Physical native visual/interaction checks, Linux/Windows
and scale checks remain unrun.


## Compact ribbon dropdown guidance (2026-11-21)

Customisable ribbon dropdowns now use compact single-line command rows with
icons, names, effective shortcuts and independent pin/reorder controls. Registry
descriptions and disabled reasons move into native hover tooltips and accessible
descriptions; disabled command rows also carry the tooltip on their container.
Routine pin/reorder/overflow guidance moves to heading/trigger tooltips. Saved
preference/storage issues and unknown retained pins remain visible. Dropdown
width is bounded to 340 px, long labels ellipsize with full names in tooltips,
and reset/close actions share the footer line. Captured targets, availability,
keyboard ownership and pinning effects keep their existing owners.

Verification on **2026-11-21, macOS/aarch64**: frontend formatting and
TypeScript/Vite build passed. The desktop gate passed native formatting,
all-target Clippy and both host Rust tests. Existing ribbon regression assertions
now check compact bounds, tooltip/accessibility guidance and retained pin-overflow
information. Browser/visual execution remains unverified under the previously
recorded sandbox restrictions; no escalation was requested. Full/UI aggregate
gates were not rerun for this presentation follow-up. Physical native pointer/
keyboard tooltip presentation and Linux/Windows acceptance remain unrun.


## Full canvas and on-canvas tool panels (2026-11-21)

The actual sheet/template/symbol canvas now spans the work area below the menu
and above the status bar, extending behind the ribbon, anchored panes and bottom
pills. The center card edge and idle movement strip are removed. Pane collapse
reveals canvas without resizing the SVG or refitting its camera. Exposed gaps
accept drawing input, while real panel/pill controls intercept their input.

Sheet text insertion now opens a titled non-modal Place text panel with focused
multiline content, exact coordinate inputs and the existing Apply/Cancel/IME/
preview/history owners. Other existing sheet tool controls share the floating
presentation. Template inline text is clamped between the overlays. Explicit
Fit uses a shared visible-area projection for sheet/template/symbol editors;
non-workspace previews retain their previous fitting behavior. See
[ADR 0130](decisions/0130-full-canvas-and-floating-tool-panels.md).

Verification on **2026-11-21, macOS/aarch64**: all **23 isolated frontend checks**
passed, including four new camera cases for portrait/landscape containment,
asymmetric/narrow overlays, centering and unmounted fallback. Frontend formatting,
TypeScript/Vite build and the desktop gate passed, including both native-host
Rust tests. Browser regression assertions were updated for invariant full canvas
bounds/revealed pane space; a new real-state workflow covers overlay hit priority,
paper Fit, focused non-modal text, unchanged camera/geometry during previews,
exact undo and cancellation at 1360 × 880 and 960 × 640. These browser workflows
and visual screenshots remain **unverified** under the previously recorded
sandbox restrictions; no escalation was requested. Full/UI aggregate gates were
not rerun; earlier incomplete results remain recorded above. Native visual/
pointer/IME acceptance, Linux/Windows and scale checks remain unrun.


## Captured electrical explorer actions (2026-11-21)

UI3.1 now has right-click and Context Menu/Shift+F10 actions for one explicitly
selected electrical explorer object. Existing Properties, device/terminal/symbol
part/label reviews, cable core/part reviews, conductor/route endpoint/numbering,
route editing and symbol editing appear where applicable. These reuse the shared
registry/availability/shortcuts/tooltips and central dispatcher; no actions or
project schemas were added. The selected target/context is deep-captured after
navigation succeeds, and changed/superseded openings are rejected. Pending fields,
composition, active tools, gestures and editor work are protected. Cancellation
restores the row by stable identity; command handoff leaves focus to the review.

The [integrated workflow tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21)
refines UI3–UI5/UI4 in the current roadmap. Canvas counterparts, linked picking,
active-tool guidance, object search, electrical tracing, repeat placement,
navigation and Make local/ownership work remain tracked follow-ups. See
[ADR 0131](decisions/0131-captured-electrical-explorer-actions.md).

Verification on **2026-11-21, macOS/aarch64**: all **27 isolated frontend checks**
passed, including four new controller cases for exact capture, delayed revision
changes, blocked/rejected selection and focus-safe cancellation/command handoff.
The handoff check caught a focus restoration error, which was corrected before
the final pass. Frontend formatting, TypeScript/Vite build and the desktop gate
passed, including both native host Rust tests. Two real-state browser workflows
were added for device mapping/one-conductor numbering preselection, keyboard
navigation/dismissal, unchanged document/history and retained unfinished fields.
These browser workflows remain **unverified** under the previously recorded
sandbox restrictions; no escalation was requested. Full/UI aggregate gates were
not rerun for this frontend slice; earlier incomplete results remain recorded.
Native pointer/IME/accessibility checks, Linux/Windows and scale remain unrun.


## Canvas context and linked exact-object navigation (2026-11-21)

UI3.1 now shares its captured single-object menu between the electrical explorer
and sheet canvas, including keyboard Context Menu/Shift+F10 access. Applicable
drawing-only Move/Rotate/Mirror/Delete commands join the existing electrical
reviews. Symbol menu behavior uses the same owner while retaining its existing
label. Removing a representation preserves the physical equipment. Cancel returns
to the originating surface; a chosen command owns the subsequent focus.

UI3.2a adds registered **Find in explorer** and **Locate on drawing** actions in
context menus, View and command search. Find reveals the exact row and closed
ancestors without panning. Locate resolves the exact representation's attached
sheet, preferring a captured matching sheet and otherwise requiring one unique
destination. Physical objects and ambiguous alternatives are not guessed. Native
and browser delivery share the dispatcher, original revision and monotonic input
stream. Navigation is deferred until the initiating action releases its busy
state, then uses existing guarded sheet activation and exact reveal.

An additive bridge projection carries exact target/revision/sheet identities;
contextual availability queries now also carry registry reasons. Late responses
retain their existing query guards. Workspace/editor/navigation registrations
are extracted from the defaults table; the registry inventory is **132** and
persistence schemas remain unchanged. See [ADR 0132](decisions/0132-canvas-context-and-exact-object-navigation.md)
and the [integrated tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21).
Mixed context actions, physical representation choosers, transient hover
cross-highlighting, Select other and electrical tracing remain follow-ups.

Verification on **2026-11-21, macOS/aarch64**: all **five new bridge tests** and
**13 registry/router tests** passed using the documented native target cache.
They cover read-only exact targets, preferred/ambiguous sheets, physical/mixed
selection rejection, stale/replayed requests, active tools and registry reasons.
All **28 isolated frontend checks** passed,
including canvas-origin capture/cancel focus. Frontend formatting/build and the
desktop gate passed, including both native-host Rust tests. Two real-state browser
workflows were added for canvas → explorer → drawing and unavailable physical
destinations; their execution and native visual interaction remain unverified
under the previously recorded sandbox restrictions. No escalation was requested.
The final `cargo xtask full` gate passed in full using the documented native
target cache: dependency boundaries, Rust formatting, warning-denied all-target
Clippy, all workspace tests, doctests and warning-free rustdoc. The final desktop
gate passed as well. `cargo xtask ui` passed all bridge tests and frontend format/
build checks, then failed at browser startup because the sandbox denied the
loopback host (`Operation not permitted`). The new and existing real-state browser
workflows therefore remain unverified; no UI aggregate pass is claimed. Initial
root-cache attempts waited on another build lock and were stopped before the
successful cached full run. Native visual/interaction, packaging, Linux/Windows
and scale checks remain unrun.


### UI3.2b — linked highlighting and captured overlap picking (2026-11-21)

Delivered transient, current-view explorer/canvas highlights from real symbol,
terminal-anchor and conductor-route source identities. Added the unbound
**Select other…** action (registry inventory **133**) to canvas object menus,
View and command search. The renderer captures visible hits before dispatch,
deduplicates glyphs by identity, previews candidates and commits selection only
through the existing owner. Revisions/views/sheets/cameras, pending fields,
active tools, IME and foreground panels guard the interaction. Escape/Cancel
retains selection; geometry coincidence never creates electrical relationships.
Persistence schemas and authored drawing appearance remain unchanged.

This slice uses the last canvas pointer location. Keyboard-only location fallback,
physical destination choices, additive picking and mixed context selections
remain tasklist follow-ups. See [ADR 0133](decisions/0133-linked-highlighting-and-object-picking.md)
and the [integrated tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21).

Verification on **2026-11-21, macOS/aarch64**: `cargo xtask full` passed
(dependency boundaries, formatting, warning-denied all-target Clippy, workspace
unit/integration/regression tests, doctests and warning-free rustdoc), using the
documented native target cache. The desktop gate passed, including both native
host Rust tests. All **34 isolated frontend checks** passed; bridge navigation/
picking coverage is now **eight tests**, with symbol-link coverage in the existing
library integration test. `cargo xtask ui` passed bridge tests and frontend
format/build checks, then failed before browser execution because the sandbox
denied the loopback Rust host (`Operation not permitted`). The new overlap browser
scenario is therefore unverified. Vite retains its advisory chunk-size warning.
Documentation links and whitespace checks passed. No permission escalation was
requested; native visual interaction, packaging, Linux/Windows and scale checks
remain unrun.


### UI3.2c — explicit physical-object drawing destinations (2026-11-21)

Locate on drawing now offers actual device, terminal, conductor and cable
appearances across attached sheets, with stable sheet/view/representation labels
and identities. Repeated view placements remain distinct; unplaced sources and
unattached views are unavailable. Exact drawing targets retain their current/
unique-sheet fast path and offer choices for unresolved sheet ambiguity.

Browsing/cancelling keeps selection and camera; current-view previews use the
existing highlight owner. Choosing reuses the registered action with the original
source/revision and typed target/view/sheet validation. Foreign destinations,
stale/replayed callbacks, tools and pending inspector input are rejected without
history changes. Navigation queue/dialog ownership is extracted from the frontend
composition root. Registry inventory remains **133** and persistence is unchanged.
See [ADR 0134](decisions/0134-physical-object-drawing-destinations.md) and the
[integrated tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21).

Verification on **2026-11-21, macOS/aarch64**: all **39 isolated frontend checks**,
**11 navigation bridge tests**, **two headless destination/dispatcher tests** and
the existing symbol-library integration suite passed. Frontend formatting/build
and the desktop gate passed, including both native-host Rust tests. `cargo xtask
ui` passed bridge tests and frontend format/build, then failed at browser startup:
the sandbox denied the loopback Rust host (`Operation not permitted`). The updated
real-state source-choice browser workflow therefore remains unverified. No
permission escalation was requested. Vite retains its advisory chunk-size warning;
native visual interaction, packaging, Linux/Windows and scale checks remain unrun.
The final `cargo xtask full` gate passed using the documented native target cache:
dependency boundaries, formatting, warning-denied all-target Clippy, all workspace
unit/integration/regression tests, doctests and warning-free rustdoc. Updated
local documentation links and whitespace checks passed.


### UI3.2d — keyboard overlap starting points (2026-11-21)

Select other now starts from one selected, visible drawing representation for
keyboard context menus and View/command search, without a prior pointer position.
Bounded rendered-geometry and bounds samples must pass actual SVG hit testing;
empty bounds, foreground panels and offscreen points do not become candidates.
Prefer a sample with more actual overlaps, retaining stacking order and stable
identities. This is a representative-point workflow, not an exhaustive crossing
search; pointer picking can choose another part of an object.

The camera/selection stay unchanged until explicit choice. Pointer fallback
expires after revision/view/sheet/camera/viewport changes; selected-anchor changes
invalidate keyboard proposals/replies. Existing action delivery, IME/tool/pending
input guards, preview and cancellation remain. Initial unloaded canvases are
protected. Registry inventory remains **133**, and persistence, authored geometry,
layout and committed commands are unchanged. See [ADR 0135](decisions/0135-keyboard-overlap-starting-points.md)
and the [integrated tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21).

Verification on **2026-11-21, macOS/aarch64**: all **45 isolated frontend checks**
passed, including six new keyboard/sampling regressions. Final frontend format/
build and `cargo xtask full` passed (boundaries, formatting, warning-denied
all-target Clippy, workspace tests, doctests and warning-free rustdoc), using the
documented native target cache. The desktop gate passed, including both native
host Rust tests, and was rerun successfully after broadening the sampler to all
rendered primitive types. `cargo xtask ui` passed bridge tests and frontend
format/build, then failed before browser execution because the sandbox denied
the loopback Rust host (`Operation not permitted`). The updated Shift+F10 and
command-search browser scenario remains unverified; no permission escalation was
requested. Vite retains its advisory chunk-size warning. Local documentation
links and whitespace checks passed. Native visual/keyboard interaction, packaging,
Linux/Windows and scale checks remain unrun.


### UI3.2e — additive picking and whole-selection menus (2026-11-21)

Select other now offers Add to selection plus Shift-click / Shift+Enter. It retains
the original captured group and applies an identity union, keeping already-selected
objects selected. Replacement stays explicit and cancellation does not apply mode
changes. The selection owner validates exact targets/baseline/view/revision through
a read-only inspect request, then rejects changed contexts, newer selection requests,
pending fields and backend failures before applying local selection.

Right-clicking an already selected canvas/explorer member preserves the group.
Canvas menus expose whole-group Properties, supported layout and drawing-only
Delete; explorer groups expose Properties. Single-object reviews/navigation are
omitted for groups. Captured layout action booleans/reasons now join the existing
registry query; host target restrictions and existing undo semantics remain. Canvas
keyboard menus support groups, with explicit pointer input still required for
ambiguous group overlap anchors. Registry inventory stays **133**, and model,
persistence, authored geometry and workspace layout are unchanged. See [ADR 0136](decisions/0136-additive-picking-and-selection-menus.md)
and the [integrated tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21).

Verification on **2026-11-21, macOS/aarch64**: all **56 isolated frontend checks**
passed, including eleven new additive-selection/menu/acceptance cases. All **12
navigation bridge tests** passed, including captured group-layout availability.
`cargo xtask full` passed with the documented native target cache (dependency
boundaries, formatting, warning-denied all-target Clippy, workspace tests, doctests
and warning-free rustdoc). Final frontend format/build and the desktop gate passed,
including both native-host Rust tests. `cargo xtask ui` passed bridge tests and
frontend format/build, then failed before browser execution because the sandbox
denied the loopback Rust host (`Operation not permitted`). The added additive/
group-Properties/delete-and-Undo browser workflow remains unverified. No permission
escalation was requested. Vite retains its advisory chunk-size warning. Native
visual/keyboard interaction, packaging, Linux/Windows and scale checks remain unrun.


### UI3.3a — text and symbol placement guidance (2026-11-21)

The shared text/symbol placement owner now exposes content/position stages,
next-step instructions, local preview errors and snap feedback. A presentation-only
component retains the actual controls and keeps the title/Apply/Cancel outside the
scrolling body of the existing bounded non-modal canvas panel. Native Exact position
disclosure starts expanded, without adding persistent layout preferences.

Invalid previews retain exact input and cannot enable Apply with an older token.
Repeated pointer feedback does not rewrite the live stage or repeat identical
preview errors; latest-preview draining, cancel/generation guards, composition,
multiline input, existing-device read-only designation and exact units stay with
the original tool. Begin/commit failure cleanup is unchanged. Movement/layout,
path/primitive and wire/route guidance remain later slices, as do repositioning,
remembered panel placement and dragging. Registry inventory remains **133** and
model, storage, authored appearance and command/undo semantics are unchanged.
See [ADR 0137](decisions/0137-text-and-symbol-tool-guidance.md) and the
[integrated tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21).

Verification on **2026-11-21, macOS/aarch64**: all **61 isolated frontend checks**
passed, including five new placement-controller/queue/presentation cases. They
cover local errors/input retention, invalid/late token behavior, serial preview
commit, cancellation, non-repeated live announcements, numeric disclosure and
existing-device symbol input. Final frontend formatting/build, `cargo xtask full`
(boundaries, formatting, warning-denied all-target Clippy, workspace tests, doctests,
warning-free rustdoc) and the desktop gate passed using the documented native target
cache; both native-host Rust tests passed. `cargo xtask ui` passed bridge tests and
frontend format/build, then failed before browser execution because the sandbox
denied the loopback Rust host (`Operation not permitted`). The new error/disclosure/
scrolling/footer browser case remains unverified. No permission escalation was
requested. Vite retains its advisory chunk-size warning. Native visual/keyboard
interaction, packaging, Linux/Windows and scale checks remain unrun.


### UI3.3b — path and two-point shape guidance (2026-11-21)

The shared guided-panel presentation now serves text/symbol, path and line/rectangle
controllers. Paths expose accepted-point stages and retain Add/Back/Finish/Cancel
outside the scrolling controls, with local preview errors and native coordinate
disclosure. Line/rectangle tools add a start/finish guide and Cancel without changing
click–click or drag-release completion. Inactive guided panels are explicitly hidden.

Path intent ordering, latest validation before Finish, exact tokens and existing
undo commands remain. Coordinate composition/repeats and native summary Enter/
Space/Tab now retain their control ownership; Escape still cancels. Delayed shape
start work captures its original session/generation before waiting, and stale begin,
vertex/commit replies and cleanup cannot change a replacement tool. Registry count
remains **133**, with no model/persistence/source/geometry changes. Movement/layout,
wire/route guidance and panel positioning/dragging remain later work. See [ADR 0138](decisions/0138-path-and-shape-tool-guidance.md)
and the [integrated tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21).

Verification on **2026-11-21, macOS/aarch64**: all **67 isolated frontend checks**
passed, including six new path/shape/disclosure cases using the real controllers,
preview queue, two-point gesture and desktop input boundary. Coverage includes
accepted-point order, invalid input/token guards, Back/Finish, line/rectangle
completion, replaced initialization/start/commit work and native disclosure keys.
Final frontend format/build, `cargo xtask full` (boundaries, formatting,
warning-denied all-target Clippy, workspace tests, doctests and warning-free rustdoc)
and the desktop gate passed with the documented native target cache; both native-host
Rust tests passed. `cargo xtask ui` passed bridge tests and frontend format/build,
then failed before browser execution because the sandbox denied the loopback Rust
host (`Operation not permitted`). The new path-stage/error/disclosure/footer and
shape-stage/cancellation browser cases remain unverified. No permission escalation
was requested. Vite retains its advisory chunk-size warning. Native visual/keyboard
interaction, packaging, Linux/Windows and scale checks remain unrun.


## Browser acceptance after floating tool migration (2026-11-22)

The user-provided unrestricted run reached Chromium with 262 of 280 checks passing.
Reproduction confirmed outdated pointer/locator assumptions and shared test fixture
leakage: world coordinates fell beneath the new floating panels, symbol chooser
locators followed the same-named placement panel, disabled reasons had moved to
accessible tooltip descriptions, and overlap tests retained created labels.

Updated pointer fixtures expose the complete gesture using real middle-button
panning and verify that SVG receives the input; exact geometry, snapping, delayed
preview, cancellation and undo assertions are retained. The symbol chooser locator
now stays scoped to the actual modal, tooltip assertions use the delivered
attributes, and overlap tests restore the temporary project in `finally` and wait
for asynchronous highlight dismissal. No production code, schema or authoritative
editing policy changed.

Verification on macOS/aarch64: focused reruns covered all 18 reported failures;
`cargo xtask ui` then passed bridge tests, frontend formatting/build and all 280
frontend/browser checks (67 isolated checks and 213 real Rust-backed browser cases).
`cargo xtask desktop` also passed frontend formatting/build, host formatting,
warning-denied Clippy and both native-host Rust tests. The cached native Cargo
target was used. Local loopback servers and a separate Playwright Chromium profile
ran outside the sandbox with explicit user approval; normal browser data was not
needed. Vite retains its advisory chunk-size warning.

This closes the previously blocked browser acceptance for UI3.1/UI3.2 and delivered
UI3.3a/b guidance. The earlier blocked records remain historical. Physical native
pointer/IME/accessibility interaction, packaging, Linux/Windows and scale checks
remain unrun in this slice. The full Rust gate was not repeated for these test and
documentation-only changes; its previous result remains recorded above.


## Movement and layout tool guidance (2026-11-22)

UI3.3c migrates Move, Rotate, Mirror, Align origins and Distribute origins to the
shared on-canvas panel. Retained fields and actual Apply/Cancel buttons share the
scrollable-body/fixed-footer contract. Move explains its reference and absolute
destination; layout explains explicit pivots, exact alignment coordinates and
retained distribution extrema. Unchanged layouts identify their no-edit Apply.
Preview validation failures stay beside the fields, preserve raw values and
prevent an old token being applied. Duplicate pointer messages are suppressed;
exact input protects composition and repeated Enter/Escape. Closed proposals,
captured contexts, drag-release draining, source ownership and exact history remain
with the existing controllers and application commands. No schema or registry
inventory change. See [ADR 0139](decisions/0139-movement-and-layout-tool-guidance.md).

The aggregate browser run also exposed a timing assumption in the overlap-picker
fixture: key delivery was treated as completion of Fit, allowing a menu capture
before the camera effect settled. The fixture now waits for the actual Fit reply,
busy release and final placed selection; a deliberately delayed Fit response covers
that ordering. Production picker freshness guards remain unchanged.


Verification on 2026-11-22, macOS/aarch64: all 287 frontend/browser checks passed
(72 isolated controller/preference checks and 215 real Rust-backed browser cases),
including five new retained-controller checks, two new movement/layout panel cases
and delayed-Fit picker coverage. `cargo xtask ui` passed bridge tests, frontend
format/build and the complete browser run. The full Rust gate passed dependency
boundaries, formatting, warning-denied Clippy, workspace tests, doctests and
warning-free rustdoc. The desktop gate passed frontend checks, native-host
formatting, Clippy and both Rust tests. Cached native Cargo targets were used.
Browser servers/Chromium ran with the user's existing explicit local-test approval.
Vite retains its advisory chunk-size warning. Physical native pointer/IME/
accessibility interaction, packaging, Linux/Windows and scale checks remain unrun.
Wire/route guidance and panel repositioning remain later work.


## Wire and route tool guidance (2026-11-22)

UI3.3d shares the retained on-canvas panel across Wire, conductor-first W routing
and segment/interior-vertex editing. Fixed footers retain the actual action
buttons; local errors/preview feedback and explicit stages distinguish electrical
pin choices, accepted bends, existing/new conductor choice and no-edit route
selection. Geometry fields use the real segment axis or vertex X/Y in an initially
expanded native disclosure. Raw invalid input is retained; part-choice requests
lock stale Apply until acknowledged. Composition/repeats, cancelled/replaced work
and pending-commit input are guarded while preserving ordered click intent,
closed tokens, final drag draining and exact undo. No schema, source ownership,
connectivity or action inventory change. See
[ADR 0140](decisions/0140-wire-and-route-tool-guidance.md).


Verification on 2026-11-22, macOS/aarch64: all 295 frontend/browser checks passed
(78 isolated checks and 217 real Rust-backed browser cases). Six new controller
checks cover staged wire/route intent, explicit connection choice, cancellation/
replacement, exact numeric input, composition/repeats, part-choice locking and
final drag draining. Two new browser cases cover narrow panel stages/errors,
native disclosure keys, fixed action footers and unchanged state on cancellation;
existing wire/route cases retain real pin snapping, delayed clicks, conductor
identity and exact undo/redo. Valid route previews now clear corrected status-bar
errors too, with isolated/browser regression assertions and deduplicated messages.

The final UI gate passed bridge tests, frontend formatting/build and the complete
browser suite. The full Rust gate passed boundaries, formatting, warning-denied
Clippy, workspace tests, doctests and warning-free rustdoc. The final desktop gate
passed frontend checks, native-host formatting/Clippy and both Rust tests. Cached
native Cargo targets were used; browser servers/Chromium used the existing explicit
local-test approval. Vite retains its advisory chunk-size warning. Physical native
pointer/IME/accessibility interaction, packaging, Linux/Windows and scale checks
remain unrun. Panel repositioning/remembered placement and dragging retain their
separate follow-up contract.


## Current-project design search (2026-11-22)

UI3.4 adds native Commands/Design objects modes to the existing registered palette.
A read-only bridge snapshot projects actual devices, conductors (including exact
wire numbers), cables and sheets with hierarchy/document/endpoint context. Search
keeps physical identities distinct from drawing copies, supports normalized
multiword text and collision-safe duplicate disambiguation, and renders at most
100 matches with an explicit refine prompt. Physical results reveal exact explorer
rows through the registered Find in explorer action; sheets use captured canonical
editor activation, never rebasing after asynchronous preparation. Pending input,
changed scope and detached callbacks cannot retarget navigation. Commands promotes
eight session-only recent choices with current registry availability. No new
persistence format, action ID or document authority. See
[ADR 0141](decisions/0141-current-project-design-search.md).


Verification on 2026-11-22, macOS/aarch64: all 310 frontend/browser checks passed
(90 isolated checks and 220 real Rust-backed browser cases). Two new bridge tests
cover occurrence counts, duplicate/unplaced targets, exact numbering, sheet scope,
read-only files and stale navigation. Twelve new frontend checks cover matching,
ID collisions, captured navigation, delayed sheet preparation, bounded recent
choices, IME, missing data and detached callbacks. Three new browser cases cover
grouped discovery/cancellation, exact explorer/sheet navigation, recent/native mode
keys and protected pending fields. A regression first reproduced fixed group order
placing an incidental device-ID match above an exact wire number; query groups now
follow their best-ranked match, with isolated/browser coverage.

The final UI gate passed bridge tests, frontend formatting/build and the complete
browser suite. The full Rust gate passed boundaries, formatting, warning-denied
Clippy, workspace tests, doctests and warning-free rustdoc. The final desktop gate
passed frontend checks, native-host formatting/Clippy and both Rust tests. Cached
native Cargo targets were used; loopback servers/Chromium used the user's existing
explicit local-test approval. One approval-review timeout was retried successfully;
it did not block verification. Vite retains its advisory chunk-size warning.
Physical native pointer/IME/accessibility, packaging, Linux/Windows and scale/search
latency checks remain unrun. Registry inventory remains 133; project persistence
and electrical connectivity are unchanged.

### Physical connection tracing (2026-11-22)

UI4.1a adds the registered, unbound `reports.trace` action to Reports, command
search, Review Inspect's dropdown and terminal/conductor/anchor/route context
menus. The read-only core follows actual conductor ends through all terminal
branches, retaining free ends, loops and isolated seeds. Device/cable membership,
bridges, fixed internal links and screen bonds do not add physical edges.

The bounded shared report area lists members and every attached sheet appearance,
including repeated view placements, and inspects unplaced objects by real identity.
Project/revision captures, explicit refresh of the original physical seed, stale
row removal and pending-field/IME/tool guards prevent silent rebasing. Definition
editors and different projects require returning to the applicable sheet or
starting a new trace. No persistence schema, topology or undo behavior changes.
`WorkspaceOperations` now owns shared locking, snapshot recovery and dispatch;
the composition root is 797 lines. See
[ADR 0142](decisions/0142-physical-connection-tracing.md).

Focused headless tests cover branches/loops/spares, exclusion boundaries,
immutable reads and stale observations after undo/reopening. Bridge checks cover
canonical seeds, repeated sheet appearances, exact numbering and invalid/stale
targets. Isolated frontend checks cover original-seed refresh, detached callbacks,
protected input, async inspection and queue recovery.

`cargo xtask full`, `cargo xtask ui` and `cargo xtask desktop` passed on macOS
arm64. The UI gate passed bridge tests, frontend formatting/build and all 318
frontend/browser checks (96 isolated and 222 real Rust-backed browser cases).
Two new browser cases verify exact sheet navigation, original-seed refresh after
selecting another object and pending-property protection. A focused run first
found a test fixture using an invented terminal ID; the test now obtains the actual
attachment identity, and both the focused retry and complete suite passed. The
full gate passed dependency boundaries, formatting, warning-denied Clippy,
workspace tests, doctests and warning-free rustdoc. The desktop gate passed native
host formatting/Clippy and both Rust tests, alongside frontend checks. Cached
native targets were used; loopback servers/Chromium used the existing explicit
local-test approval. Vite retains its advisory chunk-size warning. Registry
inventory is now 134 actions.

UI4.1b continuity is delivered below. Physical native pointer/IME/accessibility,
packaging, Linux/Windows and large-component performance remain unverified.

### Declared continuity tracing (2026-11-22)

UI4.1b adds the unbound `reports.continuity` action to Reports, command search,
Review Inspect's compact dropdown and captured terminal/wire/anchor/route menus.
It selects a component from the existing `ContinuityReport` and keeps physical
objects separate from terminal bridges, fixed internal links and screen ports/
bonds. Screen coverage, cable membership and device ownership do not join cores.
Free conductors and isolated terminals remain valid seeds.

The shared connection trace panel navigates real relationship participants and
attached terminal appearances, including repeated sheet placements. It creates
no fabricated object targets or relation artwork. Mode and canonical physical
seed survive explicit refresh after another object is selected; stale rows,
project replacement, pending properties and IME retain the existing protections.
No persistence schema, electrical edits, undo entries or physical wires are added.
The read-only report/export dispatch family and frontend availability policy now
have cohesive owners; the composition root is 763 lines. See
[ADR 0143](decisions/0143-declared-continuity-tracing.md).

Focused core, bridge and isolated frontend checks passed. Both new real Rust
browser cases passed: declared/physical separation, bridge participant sheet
navigation, mode/seed retention after a different selection, and protected pending
properties.

`cargo xtask full`, `cargo xtask ui` and `cargo xtask desktop` passed on macOS
arm64. The final UI gate passed bridge tests, frontend formatting/build and all
322 frontend/browser checks (98 isolated and 224 real Rust-backed browser cases).
The full gate passed dependency boundaries, formatting, warning-denied Clippy,
workspace tests, doctests and warning-free rustdoc. The desktop gate passed
frontend checks, native-host formatting/Clippy and both Rust tests. Registry
inventory is now 135 actions; project persistence remains unchanged.

The initial full UI run passed 321 checks and timed out waiting for Undo status
in an existing inspector case during a development-server source update. The
complete rerun with source unchanged passed all 322, including that inspector
case; no test timeouts or coverage were weakened. The final owning-cable label
also passed focused checks, formatting and frontend build. One automatic approval
review timed out; its permitted retry succeeded using the user's existing explicit
local-test authorization. Cached native targets and separate loopback/Chromium
sessions were used. Vite retains its advisory chunk-size warning.

UI4.1's bounded physical and declared-continuity integrations are delivered.
Physical native pointer/IME/accessibility, Linux/Windows, packaging, large-component
performance, relation artwork/direct relation seeds and device switching semantics
remain outside this validated flow. UI3.5 repeated sheet placement is delivered below.

### Explicit repeated sheet placement (2026-11-22)

UI3.5 adds **Place another** to schematic annotation/symbol tools, exact symbol
placement and new connection-label reviews. It commits the current closed proposal
and prepares a fresh one at the resulting revision. Apply/Place remains one-shot;
Escape cancels only the next preview. Content/body/binding/appearance intent is
retained deliberately, never old proposal tokens or newly generated object IDs.
New devices receive fresh terminals and an available designation with exact suffix
handling. Existing-device representations and connection labels retain their
explicit equipment identity. Labels require a fresh Preview before another commit;
editing/removal, profile/import and real-device authoring stay one-shot.

The shared continuation owner rejects changed project/revision/sheet/view, pending
input, IME, modals or another active operation. It never rebases a stale continuation
or rolls back an already committed placement when the next preparation stops.
Wire source/bend/finish stages remain the existing UI3.3d flow. No registry action,
core command family, keymap, persistence schema, library write or repeat preference
is added; inventory remains 135 actions. The composition root is 775 lines. See
[ADR 0144](decisions/0144-explicit-repeated-sheet-placement.md).

Focused isolated and bridge checks passed, including fresh identities/sessions,
stale-token rejection, exact per-placement undo, retained mappings, scope guards,
leading zeroes/large suffixes and IME/repeat protection. All four focused browser
cases passed: native footer navigation plus repeated text, new/existing-device
symbols and connection labels.

`cargo xtask full`, `cargo xtask ui` and the final `cargo xtask desktop` passed on
macOS arm64. The final UI gate passed bridge tests, formatting/build and all 332
frontend/browser checks (105 isolated and 227 real Rust-backed browser cases).
Seven new isolated checks cover guarded continuation and shared rearming/input;
three new browser cases cover repeated text, new/existing equipment and labels.
Two bridge regressions verify fresh identity/token lifetimes and independent undo.
The full Rust gate passed dependency boundaries, formatting, warning-denied Clippy,
workspace tests, doctests and warning-free rustdoc. The final desktop gate passed
frontend checks, native-host formatting/Clippy and both Rust tests. Source was kept
unchanged throughout the final complete UI run. Cached native targets and the
existing explicit local loopback/Chromium approval were used. Vite retains its
advisory chunk-size warning.

The first full UI run passed 331/332 checks: an existing control-navigation test
still expected Tab to skip directly from Apply to Cancel. It now verifies native
Apply → Place another → Cancel navigation. A targeted failing regression also
reproduced an overbroad repeat guard intercepting ordinary multiline Enter; the
guard now suppresses activation repeats while preserving native multiline editing.
Both isolated and real-browser checks cover that distinction, without weakening
timeouts or assertions about cancellation/history.

Persistent arrays, definition-editor creation extensions, durable placement
preferences, physical native pointer/IME/accessibility, Linux/Windows, packaging
and scale validation remain outside this bounded flow. UI3.6 navigation is next.

## Visited hierarchy trails and personal named views (2026-11-22)

UI3.6 now provides compact bottom-strip breadcrumbs and Back for actual visited
hierarchy sheets. The bridge exposes the existing bounded source/destination
history, including missing destinations, and returns its updated projection in
the follow-link reply. Only a contiguous path ending at the current sheet is
shown; cycles retain visit positions and manually choosing a different sheet
does not invent ancestry. Earlier breadcrumbs use captured registered Back
actions, one monotonic input per return, checking session/revision/sheet at every
step. Explicit destination activation reopens a deliberately closed sheet tab.

The registered **Named views** command, View menu and bottom Views button open a
shared camera dialog for sheets, template variants and symbol definitions. Save,
restore, rename and delete use the actual editor camera owners and preserve
document/definition data, selection, dirty state and undo history. Pending fields,
IME, tools and changed captures cannot silently complete or retarget navigation.

Personal versioned preferences combine stable project identity, file path and
exact editor identity. Reopen resolves the original saved-file scope; Save as and
file copies remain separate, while untitled cameras use session scopes. Paper,
view mapping/origin/scale compatibility prevents restoring into a changed frame;
incompatible entries remain visible until compatible again or explicitly replaced.
Malformed/unknown versions and failed storage writes retain previous data until
explicit reset. Limits are 24 views per editor, 200 total and 256 KiB. Mutations
reread current preferences and retain other scopes; this is not an atomic
cross-window storage protocol. Shared profiles and file-move/Save as migration
remain UI5/R8 follow-ups.

Registry inventory becomes **136**; project/library persistence schemas remain
unchanged. Snapshot project identity, symbol definition identity and visited-sheet
rows are bridge projections. Movement/group-layout dispatch now has a cohesive
owner, preserving central validation and exact layout checks; the main dispatcher
is 723 lines. Editor action-context construction is extracted and the frontend
root is 798 lines, with review required before further growth above 800. See
[ADR 0145](decisions/0145-visited-hierarchy-trails-and-named-camera-views.md).

Focused verification: six isolated preference/navigation/callback checks, seven
bridge navigation/editor tests, the registry/action contract tests and four real
Rust-backed Chromium workflows passed. The browser workflows cover closed source
tabs, camera CRUD and reload, pending fields, explicit unsupported-data reset and
real template/symbol camera restoration. The stronger reply-snapshot assertion
first reproduced the stale trail; the corrected bridge passes it. Browser checks
also caught and corrected pointer interception by the full-window canvas and a
test that attempted a symbol action from the template editor.

The final `cargo xtask full` and native desktop gate passed on macOS arm64,
including formatting, Clippy, workspace tests/doctests/rustdoc, core dependency
boundaries, frontend build and both desktop host Rust tests. The final
`cargo xtask ui` passed bridge tests, frontend formatting/build and all **342 UI
checks** (111 isolated frontend checks and 231 real Rust-backed browser workflows),
with no failures or skips. The existing Vite chunk-size advisory remains.
Physical native interaction, other operating systems, packaging and scale probes
remain separate. UI3.7 scope and ownership is the next integration task.

## Inspector scope and explicit occurrence ownership (2026-11-22)

UI3.7 now labels actual inspector field scope: drawing representation, electrical
object, electrical occurrence parameter or stable identity. Drawing appearance
and geometry stay independent of equipment/source locks; wire numbers remain
editable occurrence parameters. Pinned restrictions identify their owning root,
name and exact source. Selected occurrence roots distinguish pinned structure
from editable local content with historical ancestry. Placed symbols show their
immutable symbol revision and real device identity. Symbol/template draft notes
explain explicit save/adoption; Drawing defaults distinguishes inherited existing
appearance from creation presets, whose separate editors remain planned.

The audit found Make local/forgetting were implemented headless commands without
registered UI actions. The new unbound `project.subsystems.make_local` and
`project.subsystems.forget_ancestry` actions share availability, dispatcher and
monotonic input across Edit, command search, the subsystem inspector and its
context menu. Only an exact selected occurrence root qualifies; member/multiple
selections never infer a parent or unlock another occurrence. Pending fields and
IME remain protected without implicit completion.

Each read-only review names its occurrence and exact source and starts on Cancel.
The bridge retains one opaque token with original project session, context and
action; confirmation accepts no replacement root or regenerated proposal.
Cancel/Escape revokes only its token; late cancellation cannot revoke a newer
review. Changed, reopened, pending, superseded and replayed requests reject.
Make local preserves historical binding and every electrical/drawing identity.
Forget ancestry is a separate undoable operation that retains the bundled source.
Existing command inverses restore exact ancestry/pin state; sources, other pins
and shared libraries remain unchanged. Publication/adoption keep their boundaries.

Registry inventory becomes **138**; project/library persistence schemas remain
unchanged. Property scope and ownership review payloads are bridge projections.
`SheetInspection` now owns inspector composition and the existing pending-field
canvas selection handler. Selection action query IDs are extracted, leaving the
frontend root at 789 lines and central Rust dispatcher at 729 lines. See
[ADR 0146](decisions/0146-explicit-ownership-reviews-and-inspector-scope.md).

Focused verification passed: two isolated callback checks reject pending, stale,
foreign, retargeted and closed controls and retain the captured commit/cancel
token. Four bridge regressions compare full projects across
Make local, forgetting, save/reopen and exact undo/redo, while checking source and
other-occurrence preservation, cancellation, stale/foreign/pending/replayed
reviews, root-only registry eligibility and active tools. Thirteen registry/router
tests passed. Two real Rust-backed browser workflows pass review/cancel/confirm,
saved binding equality, exact undo, retained equipment/wiring/drawings and pending
field/source restriction behavior. The initial Rust test helper incorrectly used
Save as repeatedly at an existing path; it now uses the normal versioned Save
contract. No document lifecycle behavior was relaxed.

The first aggregate UI run passed 345/346 checks and caught a template-scope note
appearing inside the compact cell inspector. The note is now confined to
definition-level properties; the regression retains its no-note cell assertion
and also checks that the definition-level explanation remains visible.

The final `cargo xtask full` and desktop gate passed on macOS arm64, including
formatting, Clippy, workspace tests/doctests/rustdoc, dependency boundaries,
frontend build and both native-host Rust tests. The final `cargo xtask ui` passed
bridge tests, frontend formatting/build and all **346 UI checks** (113 isolated
frontend checks and 233 real Rust-backed browser workflows), with no failures or
skips. The corrected compact inspector and both ownership workflows also passed
in a focused three-case browser run. The existing Vite chunk-size advisory remains.
Physical native interaction, Linux/Windows validation, packaging and scale probes
remain separate. UI4's BOM/export and subsystem catalogue work, UI5 preferences
and broader lifecycle work retain their existing roadmap scope.

## Actual-occurrence bills of materials and current CSV exports (2026-11-23)

UI4.2 now exposes standalone device and cable BOM reports through Reports,
command search and a pinnable Review ribbon group. Actual occurrence rows stay
separate from expandable quantities grouped by exact part definition/revision.
Generic unassigned equipment, accepted-but-unverified findings, empty cable
assemblies and real free-ended spare cores remain visible. Drawing copies and
unused source bodies do not add physical objects. Cable quantities are assemblies,
not material purchase lengths; checked declarations keep their bounded meaning.

Rows retain real identities/scope, manufacturer/order code, exact selected source,
status and expandable contact/core maps, spare/free ends and modeled findings.
Inspect uses captured real-object navigation, including unplaced members. Pending
fields disable report navigation/export without completing them. Edits mark a
report stale until explicit Refresh, which retains its report family. Foreign
projects require a new report; closed/replaced callbacks cannot act on a new one.

Five unbound registered actions add the two views and device BOM, cable BOM and
cable core mapping CSV formats. Inventory becomes **143**. All three reuse existing
current-value encoders and the shared one-shot export token/native chooser/browser
download path. Typed captured report families enforce freshness before chooser
and completion; no completion recaptures newer data under an old token. Cancelled,
replaced, replayed, changed and reopened captures reject. Native client, project
destination and IO guards remain shared with older exports. Historical CSV APIs
remain headless and explicit; device-inventory CSV stays a separate older format.

The shared bounded report overlay retains pane/canvas geometry. Quantities/maps
expand within its scroll area; wide literal source identities scroll horizontally.
BOMs hide the unrelated wire-list header export in favor of explicit BOM controls.
`WorkspaceReports` composes trace and BOM adapters, leaving the frontend root at
790 lines and central Rust dispatcher unchanged at 729. Project/library schemas
and authoritative electrical/part state remain unchanged. See
[ADR 0147](decisions/0147-actual-occurrence-bom-views-and-current-exports.md).

Focused verification passed: four new bridge tests and seven existing export
regressions compare headless CSVs, real counts, exact quantities, generic/empty/
spare content, original bytes/history, current-value lifetime and native destination
protection. Thirteen registry/router tests and two isolated callback tests passed.
Two real Rust-backed browser cases passed BOM views, device/core-map downloads,
pending/stale controls, refresh and exact inspection. The initial browser startup
reproduced an early-controls access to the unconstructed report owner; optional
initialization fixes that ordering, and startup failures now report runtime errors
and status without weakening timeouts. The pending-export Rust fixture now supplies
an existing selected object and a monotonic metadata input as required by the
existing protocol; validation was retained.

The first aggregate UI run passed 349/350 checks. Its older BOM-keyword discovery
test expected only the two part-mapping commands. The assertion now explicitly
lists those plus the five new BOM actions; the Parts mapping query also retains
the new relevant core-mapping export. The focused discovery case passes without
changing search ranking or weakening the empty-result/keyboard checks.

The final `cargo xtask full` and desktop gate passed on macOS arm64, including
formatting, Clippy, workspace tests/doctests/rustdoc, core dependency boundaries,
frontend build and both native-host Rust tests. The final `cargo xtask ui` passed
bridge tests, frontend formatting/build and all **350 UI checks** (115 isolated
frontend checks and 235 real Rust-backed browser workflows), with no failures or
skips. The updated discovery regression also passed its focused browser run.
The existing Vite chunk-size
advisory remains. Physical native interaction, Linux/Windows validation, packaging
and scale probes remain separate. Connection exports, fixed-link authoring, subsystem catalogue
work and UI5/lifecycle tasks retain their existing roadmap scope.

## Workspace canvas refinements (2026-11-23)

The shared editor canvas no longer draws an accent-coloured inset border when
focused. Canvas focus, keyboard routing, control focus indicators and object
selection remain unchanged. This CSS-only refinement retains workspace geometry;
no new tests or Rust changes are needed. The border-only change passed the UI and
desktop gates, including all 350 UI checks.

The sheet, template and symbol canvas surround now uses one shared static radial
gradient token over its existing theme colour. It adds a subtle neutral highlight
near the upper centre and darker edges without changing paper, grid, authored ink,
camera state or exports. The final UI and desktop gates passed on macOS arm64,
including all 350 UI checks, frontend formatting/build and both native-host Rust
tests. A fresh dark-theme browser screenshot confirms the white paper and absent
accent frame. Physical native interaction and other platforms remain unverified.

The follow-up visual pass increases the neutral radial highlight/shade strength
and adds a shared soft shadow to sheet and template paper boundaries only. Grid,
ink, editor geometry and exports keep their existing rendering. The final UI and
desktop gates passed on macOS arm64, including all 350 UI checks. A fresh dark-theme
browser screenshot confirms the stronger background shading and soft sheet shadow.

## Connected wire section editing (2026-11-23)

- [x] Actual orthogonal segment/waypoint edits remove redundant straight-leg points, preserving exact no-op geometry, endpoint bindings and reversals.
- [x] Edit wire path marks the selected original section and previews a connected replacement with fixed endpoints. ADR 0149 supersedes the initial naming/shortcut: this is now the explicit Collapse section button; Delete/Backspace do not invoke it.
- [x] Whole-project validation, original-revision closed proposals and the registered action preserve exact one-step undo/redo. Required sections reject without edits.
- [ ] Diagonal direct manipulation and richer canvas click selection remain follow-up work (ADR 0148).

Verification: `cargo xtask full`, `cargo xtask ui` (352 checks: 116 isolated and 236 Rust-backed browser workflows), and `cargo xtask desktop` passed on macOS/aarch64. Focused route history and retained-preview regressions cover return-to-line simplification, removal, cancellation, invalidated tokens, exact endpoint preservation and undo/redo. The existing drag regression now asserts the simplified exact path instead of redundant stored vertices. This is host compilation/testing and browser automation, not physical native interaction or other-platform acceptance.

## Corrected wire deletion and intentional open ends (requested 2026-11-23)

The preceding connected-section removal is a collapse operation, not the requested electrical cut. Real deletion must leave the surviving pieces in place with floating ends; deleting a section must not automatically mark the resulting ends intentional. The core already permits partly/fully unterminated conductors and cable cores. Explicit no-connect intent and a complete DRC engine remain planned. The section-cut UI is now delivered in ADR 0150 below.

The [corrected integration tasklist](ui-integration-plan.md#corrected-wire-editing-scope-real-section-deletion-and-open-end-intent) records endpoint/terminal directives, true segment sub-selection and cutting, physical wire identities, cable/core mapping and all-view reviews, diagnostic behavior and acceptance checks. These tasks are not yet implemented; ADR 0148 remains a record of the earlier connected-collapse behavior.

## Two-stage wire section selection (2026-11-23)

- [x] First plain wire click selects the whole path; a subsequent click on that sole selected route isolates its nearest section. Further clicks change sections, Escape returns to whole-route selection, Shift and drag behavior retain their existing ownership.
- [x] Solid accent section highlight and authored parent wire colour distinguish scope. Picking supports horizontal, vertical and diagonal sections without electrical inference.
- [x] Captured contexts validate the original section index and open Edit wire path on it. ADR 0150 supersedes the initial shared whole-delete guard with an actual reviewed electrical cut, preserving the captured section across browser/native key and action requests.
- [x] Camera/read-only refreshes preserve a matching section. Revision, geometry, sheet and owning selection changes clear it. The earlier reconnecting operation is labelled Collapse section and no longer claims Delete/Backspace.
- [x] True electrical cutting is delivered below (ADR 0150). Intentionally-unconnected directives remain a separate task in the corrected integration plan.

Verification: `cargo xtask full`, `cargo xtask ui` (354 checks: 117 isolated and 237 real Rust-backed browser workflows), and `cargo xtask desktop` passed on macOS/aarch64. Focused checks cover horizontal/vertical/diagonal hit testing, index validation, keyboard/action whole-delete protection, first/second-click transitions, section switching, captured exact editing and preserved drag history. Browser fixtures wait for real Cancel/Redo completion before new gestures; SVG stroke overlays use attached-state assertions and a visually reviewed screenshot at `target/ui/route-section-selection.png`. These gates do not claim physical native interaction or other-platform validation. See ADR 0149.

## Actual electrical wire section deletion (2026-11-23)

- [x] Delete/Backspace or Delete selection on an isolated section creates a real closed cut proposal. The original confirmation UI was superseded by direct undoable deletion in ADR 0153.
- [x] Interior cuts leave two fixed, electrically separate pieces; end cuts trim without rerouting. Fresh B-side identities never duplicate wire numbers/core marks. Exact batch undo/redo restores the full original state.
- [x] Cable/core identity remains on the A-side; a new B-side wire is explicitly unassigned. Sole allocated core paths leave reviewed both-free spares, preserving construction/part references. Sole standalone wires are removed.
- [x] Every other-view path removal and cable/numbering consequence is listed and requires acknowledgement. Pinned ownership, pending inspector fields, stale tokens, replay and lifecycle guards remain enforced.
- [x] Existing physical/continuity reports reflect the actual split; save/reopen retains independent pieces. New free ends are unresolved, not automatically intentional.
- [ ] Intentionally-unconnected directives and complete DRC remain separate tasks. Per-view reconstruction alternatives to reviewed other-view route removal remain future work.

Verification: `cargo xtask full`, `cargo xtask ui` (357 checks: 119 isolated and 238 real Rust-backed browser workflows), `cargo xtask desktop`, and an offline/locked native debug executable build passed on macOS/aarch64. Regressions cover removal of actual continuity, fixed surviving geometry, fresh identities, cable/spare/numbering policy, exact all-view approval sets, failed acknowledgement, stale/replaced tokens, replay, lifecycle protection, cancellation, save/reopen and one-step undo/redo. The browser preview was visually reviewed at `target/ui/wire-section-cut-preview.png`. This does not claim physical native interaction, other-platform validation, explicit no-connect intent or complete DRC. See ADR 0150.

## Floating wire drafting and continuation (ADR 0151)

Drawing → Wire now starts directly at empty positions or real pins. Enter/double-click finishes floating; pin acceptance remains explicit. Free-end hover grips resume the same route: drag, release to accept a bend, then continue click routing without holding the button. A compact toolbar replaces the required pin dialog. Closed previews, exact undo/redo, original route identity/appearance/physical data and cancel behavior are preserved. Cross-view electrical attachment remains in Review wire endpoints; unmarked floating ends remain unresolved. W retains conductor-first routing.

Verified **2026-11-23, macOS/aarch64**: `cargo xtask full`, `cargo xtask ui`, `cargo xtask desktop` and the native debug build passed. The UI gate includes **359 checks** (120 isolated UI checks and 239 real Rust-backed Chromium workflows). Regressions cover floating creation, both-end continuation, explicit pin attachment, cross-view preservation, geometry-only action boundaries, accepted source-pin feedback, drag-release click routing, Enter/double-click finish, cancellation, exact undo/redo and save/reopen. Native interaction automation on WKWebView and validation on other operating systems remain separate from these host checks.

## Explicit wire joins and target feedback (ADR 0152)

Draw wire and free-end continuation target real pins (green), floating ends (cyan) and wire sections (violet), with pulsing disabled for reduced motion and red explanations for blocked joins. Click an end/section to capture and validate the exact connection. ADR 0153 removes the original extra Finish/Enter step; the click now commits directly. Hover cannot commit. End joins produce one continuous wire with compatible physical values and numbering; an allocated core retains its identity and mappings. Standalone T joins create a real junction dot, retain target A-side identity/number/marking and add an unnumbered B-side piece. Existing junctions are reused. Undo restores exact physical objects and geometry. Allocated mid-span taps, two allocated-core merges, conflicting fields/numbers, indexed pinned ownership and unresolved other views remain guarded.

Verified **2026-11-23, macOS/aarch64**: `cargo xtask full`, `cargo xtask ui`, `cargo xtask desktop` and the native debug build passed. The UI gate includes **363 Node checks** (122 isolated UI checks and 241 real Rust-backed Chromium workflows). Eight new core regressions cover every end pairing, allocated-core identity, physical/number transfer and conflicts, real three-way junctions, diagonal geometry, indexed both-free pins, cross-view guards and exact history. Three new bridge scenarios cover captured joins, save/reopen, superseded tokens and the accepted-target/late-pin race; an integer-lattice projection test covers diagonal and extreme coordinates. Browser regressions exercise cyan/purple pulsing, reduced motion, preview hit transparency, cancellation, real junction reuse and exact undo/redo, including a delayed response while the pointer crosses a real pin. Initial focused retries exposed and corrected preview-dot hit interception and accepted-target retargeting; the final complete run is clean. The macOS test-host startup allowance was increased for slow executable startup, with no product timeout or schema change. Actual native interaction automation and other-host validation remain separate.


### Direct undoable edits and explicit precision (2026-11-23)

- [x] Routine object and route drags keep geometry/snap previews without opening numeric panels; invalid releases cancel cleanly and exact final intent is drained once.
- [x] Right-click object/group **Move precisely…** enters the existing explicit coordinate tool; M/ribbon/menu/search keep their registered Move action.
- [x] Clicked wire targets connect without a second Finish; hover cannot commit, blocked/ambiguous choices still validate, one Undo reverses the complete join.
- [x] Delete selected wire sections directly, retaining exact closed proposals, cable/number/all-view consequences and one-step history; failures expose error/retry/cancel.
- [x] Make local / Forget ancestry execute the captured undoable edit without a confirmation dialog; failed proposals are released by exact token.
- [x] Table layout Apply includes surplus-cell removal without a checkbox; template Undo restores original content/IDs/geometry.
- [x] Record remaining automatic-preview candidates and preserve necessary input/mapping/external-lifecycle decisions in [ADR 0153](decisions/0153-direct-undoable-edits-and-explicit-precision.md).

Verification on macOS/aarch64 (2026-11-23): `cargo xtask full`, `cargo xtask ui` (**365 checks: 124 isolated and 241 real Rust-backed browser workflows**) and `cargo xtask desktop` all pass. Offline/locked native debug build also passes. Added/updated checks exercise direct clicked joins and T-dot reuse, pending-hover races, direct section cuts, hidden segment/vertex/object drag controls, group right-click precision entry, invalid-release cancellation, exact table restoration, direct ownership changes and preserving consequence feedback instead of overwriting it with Ready. Core/bridge stale/replay/pinned/cable guards remain covered by the full gate. The original browser expectations for confirmation panels were updated to test direct edits and monotonic revision advancement through undo. Physical native interaction and Linux/Windows runtime acceptance remain unverified.


### Automatic form previews and one Apply (2026-11-23)

- [x] Remove mandatory Preview buttons from numbering, junction/splice, terminal bridge, cable grouping/spares/construction, manufacturer/cable part mapping, subsystem adoption and template adoption forms.
- [x] Keep comparison evidence and exact raw input editable while previewing; one Apply freezes input, drains the latest proposal and commits only a valid closed token.
- [x] Invalidate superseded/composing/replaced callbacks; capture raw-draft review IDs and wait for raw drafts before complete previews.
- [x] Preserve explicit map/variant/transfer/route-removal/unverified choices, cable edit modes, pinned ownership, core validation, save/reopen and exact undo/redo.
- [x] Direct Remove bridge and Collapse section without a second approval; Ctrl/Cmd+Enter directly applies supported part/subsystem forms.
- [x] Keep publication and external lifecycle decisions outside project undo; retain existing automatic symbol adoption.
- [x] Add actual controller and real delayed-preview browser regressions for latest exact input, duplicate Apply, invalid recovery, composition, cancellation/replacement and one-step undo.

See [ADR 0154](decisions/0154-automatic-form-previews-and-single-apply.md). Verified on macOS/aarch64 (2026-11-23): `cargo xtask full`, `cargo xtask ui` (**370 checks: 128 isolated and 242 real Rust-backed browser workflows**), `cargo xtask desktop` and an offline/locked native debug build all pass. The actual numbering controller covers delayed latest-field Apply, duplicate clicks, invalid recovery, composition and replaced/cancelled forms. Real browser workflows exercise all migrated forms, direct bridge removal/section collapse, explicit incomplete/invalid mappings, raw-draft restoration, exact numbers, comparison evidence, no-op history and save/reopen/undo. A delayed real numbering request confirms one Apply commits only the final exact values and one Undo restores the original numbers. Existing stale/replay/pinned/electrical/schema boundaries pass in the full core/bridge gate. Physical native interaction and Linux/Windows runtime acceptance remain separate.

### Generic cable library and core-count presets (2026-11-23)

- [x] Dedicated library construction workspace with nested layers, independent or bonded screens, core identities, schematic SVG views, editable selection and a core schedule. Schema v5 persists construction on manual revisions. Dimensional packing, project adoption and assembly documentation remain future work.
- [x] Symbol and cable libraries share a scrollable inspector with a fixed action footer and a tag-pill editor. Symbol canvas gesture guidance is available under Editing help in its navigator.
- [x] Cable construction and project core editors offer a shared 36-swatch palette, optional custom colours and a clear action for unspecified colours.
- [x] Schema v6 supports optical fibre cores and hybrid library definitions. Schematic creation copies electrical slots only. Construction tree actions, individual view fit and schedule commands live in their respective panes.
- [x] Project cables have a selectable core cross-section. Mark, insulation stripes and exact nominal area copy to new project cores and can be edited per occurrence with undo.
- [x] Routine saves replace the current working copy. Each closed revision retains a single snapshot. New revision advances the number explicitly. Duplicate starts an editable, independent cable type from the selected save.

- [x] Typed immutable generic cable bodies with 1–128 cores, independent of physical cable and manufacturer-part data.
- [x] Stable user categories/subcategories, rename/reparent/empty removal, tags, descendant-scoped search, meaningful named literal properties, optional maker/part/provenance descriptions and portable photos.
- [x] Cable tag pills support free entry, keyboard and pointer suggestions from active library tags, case-insensitive reuse and accessible removal.
- [x] Three-pane main-window Cable library from Library ribbon/Edit/search; exact revision selection, inline invalid-input retention and Save/Revert.
- [x] Versioned independent local `cables.json`, strict v1 DTO/persistence separation, immutable history, soft removal/restore, photo budgets/deduplication and cooperating-writer conflict protection.
- [x] Captured name/count preset into the existing cable creation review, with user-chosen overview endpoints, real both-ends-free cores and exact one-step project undo. Type metadata is not a checked manufacturer assignment or persistent project type pin.
- [x] Domain/store/bridge regressions for invariants, invalid input, photos, external failures, stale/pending/replayed requests, persistence and project handoff.

See [cable library contract](cable-library.md) and [ADR 0155](decisions/0155-generic-cable-library-and-core-count-presets.md). Focused domain, store, bridge and search regressions pass. The Rust-backed browser workflow verifies nested categories, named properties, tags, photo persistence and exact older-revision core creation with one-step Undo. On macOS/aarch64, the full Rust and desktop checks, all 374 UI checks and the offline native debug build passed on 2026-11-24. Per-core editing/adoption and physical native/other-platform acceptance remain extensions.

### Cable specifications and schematic classes

- [x] Searchable versioned cable specifications, named property categories, editable material/fire choices, linked area and AWG, installation-specific B2 reference and descriptive factory ends.
- [x] Optional diameter and installation/continuous-flex bend radii in mm, impedance in ohms, and paired attenuation (dB/100 m) and frequency (MHz) on each library revision.
- [x] Library creation copies nominal area to new spare cores and functional class to the real cable. Overview strokes use workspace class colours. Classified projects use v32, nested electrical bodies v10 and classified subsystem libraries v8. See the [cable library workflow](cable-library.md).

Verified on macOS/aarch64 with the full Rust gate, 374 UI checks, desktop gate and offline native build. The browser regression covers editable classification, both gauge directions, reference-current changes and unsupported insulation, class colour/reset, and moving a property into a named category.
