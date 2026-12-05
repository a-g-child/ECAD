# Current capability checklist

The desktop opens the **Project explorer** on a normal launch. **Projects → Explore** searches recent project filenames and paths, including .ecad files directly inside folders added by the user. Browse also accepts legacy JSON projects. Opening uses the existing guarded document lifecycle.

**Place symbol** closes the symbol library and starts pointer placement with the selected revision and its default bindings. Each sheet click places one new device and prepares the next unused designation. Escape discards the pending copy. The compact placement bar exposes the ID and exact X/Y coordinates. **Place with options…** groups the symbol preview and pin mapping in an expandable section of the exact-position and terminal-mapping review.

**File → Save As** suggests `project.ecad`. Open accepts both `.ecad` and legacy `.json` projects. Finder identifies `.ecad` files as ŒCAD projects with the ŒCAD icon. The underlying project data uses the existing JSON schema.

**Electrical → Global labels** starts continuous placement. Click a point on the schematic, enter a net name and press Enter. Tab completes a suggested name, tapping Shift cycles matches, and the dropdown browses every project net. A new name and its first placement share one undo step. Escape exits. **Manage named nets…** in the Electrical explorer creates, renames and deletes project nets. Crossings offer a choice of runs. Choose **Cable reference** for the bundle or an individual core for signal membership. Each wire or core accepts one named net across views. Click a tag to select it and show its name and attachment in the inspector. Double-click to edit the name directly, or drag to move or reconnect. Renaming or removing the last placement of a net cleans up its old name in the same undo step. Other placements keep their original net. Label placement and movement use the sheet’s grid snap setting and tolerance. A short lead marks each label’s attachment point with an open ring when free and a filled dot when attached. Draw Wire highlights free tags and can start or finish at their tips, including when dragging an existing free wire end onto a tag. While drawing a cable between connectors, click a free tag along the path to attach a whole-cable reference. Routing and attachment commit together. Names alone use v45 and placed labels use v46.

**File → Preferences…** and the header cog open workspace preferences. **Object defaults…** saves drawing appearance, caption formatting and wire route presets in the user configuration directory. New wire routes and cable overviews currently share the route stroke preset. Each new project starts with a copy. Existing projects retain their settings, editable under **Edit → Drawing defaults…**.

Right-click a sheet in the Pages tree and choose **Delete sheet** to remove it from its document. The status bar offers **Undo sheet deletion** while that deletion is the next project undo, including after deleting the final sheet. It restores the sheet in its original position. Its source drawing view is retained. **Rename sheet…** opens the same sheet with its title selected and its drawing number available to edit.

Grid settings include independent major and minor intensity sliders for dots and lines. Each editor remembers its settings locally. The midpoint keeps the original grid colours.

In the template editor, Delete or Backspace removes selected artwork or a table explicitly selected in the navigator. Undo restores the complete object. Right-click artwork or cells on the canvas or in the navigator for their editing commands.

In **Text and variables**, recognised references appear as pills. In Prism, their outlines use the same gradient as focused fields. Backspace after a pill or Delete before it removes the entire reference in one local edit.

The Prism interface palette pairs Charcoal surfaces with violet actions, blue selections and pink symbol highlights. Focused fields and keyboard controls use a pink-to-violet outline in both modes. Sepia and Dark paper use softer minor divisions with stronger major lines.

The desktop application is named **ŒCAD** (Open ECAD). The workspace header, browser favicon and packaged desktop icons share an isometric blue and pink cube with raised wiring and junction pads. The source artwork is in `apps/desktop/app-icon.png`. The macOS desktop build refreshes the Dock icon in the application bundle.

Closing the main desktop window and choosing Quit use the same project review. With unsaved project changes, choose **Save and close**, **Discard and close** or **Cancel**. An untitled project opens Save As. Cancelling the chooser or encountering a save conflict keeps the project open. A pending template, symbol, library or drawing operation shows what to finish or discard in its editor before closing.


Template **Sheet fields** offers custom text and presets for drawing, check and approval dates, sign-off names, drawing status and scale. Apply a field and insert it in cell or free text via **Insert variable → Sheet entries**. In **Sheets and paper**, type a separate value for each sheet. Clear its override to restore the template default. For a date shared across the project, set **Project issue date** in Project properties and insert **Project → Issue date**. Dates retain their entered spelling.

The detached desktop drawing template explorer previews saved paper layouts and hands new or selected drafts to the main editor. A visible Save template command publishes validated edits. The explorer supports search, revision and variant selection, independent duplication, and confirmed deletion of a library family while preserving project copies.

The symbol/MFP mapper now uses a compact shared Automatic/Custom reference workflow. Schematic and symbol-library targets are fixed; catalogue-only references can map without ratings or an acknowledgement form. Assigned MFPs sit beneath symbols, with default-part selection in the symbol inspector. Project v36 retains mode and exact offline bindings; library v5 retains Automatic intent. See [ADR 0166](decisions/0166-reference-only-part-assignment.md).

Drawing line styles now offer **Solid**, **Dashed**, **Dotted** and **Dash-dot** on sheet paths, circles/ellipses, wire routes and placed symbol outlines. Select **Line style** in Appearance; **Use default** restores inheritance. Drawing defaults set the project fallback. Symbol-definition shapes and template artwork expose the same choices through their existing property completion, with exact undo/redo and portable save/reopen. See [ADR 0164](decisions/0164-line-patterns.md). Custom dash lengths and phase, template borders/table rules and print/export parity remain future work.

Generated parallel-wire fans now leave at least 5 mm of straight wire at both connector banks before turning. The shortest fan member also has this exit, and existing border-turning fans are repaired on movement without crowding neighbouring lanes. The corridor reserves room for both exits; insufficient room rejects without changing the document.

Moving a device with parallel orthogonal connections now retains separate bend channels based on the existing pin pitch. The top/middle/bottom wires stagger their horizontal lead-ins when a bank moves down; upward, mirrored and vertical arrangements follow their corresponding spatial order. Simple previously collapsed paths recover on movement. Separate authored lanes and rigid whole-group routes retain their geometry; insufficient channel room rejects the move preview. Electrical endpoints stay fixed to their real terminals and Undo restores exact prior paths. This is a bounded local corridor policy, not global obstacle routing. See [ADR 0161](decisions/0161-parallel-wire-bend-spacing.md).

Enclosure-selected assemblies containing symbols, owned pins and their connecting wires can be dragged directly from a selected body, pin or wire. Internal wires move once with their anchors, retaining their exact path and electrical bindings. Release commits one undoable move; mirrored representations keep their reflection. Explicit wire selections require both attached ends to be carried by the selected group. See [ADR 0160](decisions/0160-complete-assembly-group-movement.md).

Schematic **Mirror selection** now includes complete placed symbols alongside artwork and standalone anchors. Existing pivot/axis previews retain readable text, immutable symbol sources and electrical pin identity. Internal routes reflect every vertex; boundary routes adjust locally. Exact undo/redo, movement and revision adoption retain reflection state. Mirrored occurrences save in project v34/symbol v4; unmirrored files retain their earlier compatible format. Placed-symbol rotation and picture mirroring remain unsupported. See [ADR 0159](decisions/0159-schematic-symbol-mirroring.md).

The ribbon highlights the current drawing tool through successive placements. Escape returns to selection. Line, Rectangle, Circle, Ellipse and Polygon stay active after placement in the sheet, symbol and template editors. Escape exits and discards any unfinished shape. Each completed shape is one undo step. Click the first point to reveal compact dimension fields, or drag to place directly. Polygons also offer a side count before the first point. **Edit → Repeat last shape** (Shift+R on the canvas) restarts the most recently completed two-point shape tool in that editor. Cancelling a different shape or undoing a placement retains the last completed tool for the current session.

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

Sheet, symbol and template rectangle properties include a two-by-two corner grid and a shared radius in the current drawing units. Selected corners render as circular arcs. Corner rounding survives save and reload, and applying it is undoable.

Sheet **Draw → Modify** provides trim, extend, fillet, chamfer and parallel offset for straight graphical lines. A compact cursor field sets radius, equal setback or distance. The original-revision preview commits as one undoable transaction. Fillets between lines retain one circular arc through the start, radius point and end. Projects containing these arcs use v44. Older sampled fillets offer an undoable **Convert to circular arc** in Geometry. Exact rectangle corner radii remain available through Corners.

The Draw ribbon exposes Fillet and Chamfer under Corners for selected rectangles on sheets, in symbols and in templates. Fillet opens the individual corner toggles and Chamfer focuses the setback field. Applying a positive setback bevels all four corners and retains the artwork identity as a closed eight-sided path. Undo restores the rectangle and its resize grips.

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

The main header combines project commands and global command search. On macOS it shares the native title bar with the window controls. The main editor opens maximized to the available desktop area, retaining normal window controls without entering full-screen mode. Open sheets from the Pages tree and switch between them with the bottom editor pills.

The [UI design specification](ui-design-specification.md) sets the staged visual direction. The first slice adds the Charcoal default palette, subdued selection and category-coloured ribbon glyphs. The shell uses 32 px pane headers, raised header surfaces, flat side panels with a canvas-facing edge, and a 24 px status strip. The [verification profiles](testing-strategy.md#local-check-profiles) include a three-workflow UI smoke check and named browser runs. The ribbon shows one horizontal row of tools per tab, with 24 px icons above single-line captions, group titles below and a persisted 28 px tab-only layout available from the ribbon, View menu, Preferences and command search. Drawing and definition inspectors and the cable library share native collapsible property headings. Sheet text uses a multiline content editor, shared formatting toolbar, exact X and Y spin boxes and collapsed diagnostic properties. Drawing labels can select compatible project styles and reset local overrides. Templates, symbol text and supported connection-label channels use the same formatting controls, with independent bold and italic toggles beside the alignment groups.

The native cable catalogue opens in its own modeless window beside the schematic (the browser harness uses the application window) with a category browser, sortable results and an inspector that identifies unsaved edits. Column dividers support drag and keyboard adjustment. Proportions persist across sessions and can be reset above the table. Libraries, report panes and management dialogs share a labelled close icon in the header.

Drawing → Symbol opens the symbol library to choose the revision for placement. In this picker, double-clicking a result or pressing Enter continues to placement settings. In the library browser, the same gestures edit the selected revision. Editing a built-in saves a revision of the same definition to My library. Duplicate creates a separate definition. Confirmed deletion removes the entire catalogue definition, including its revisions, and suppresses deleted built-ins on reload. Placed project symbols retain their bundled revisions.

The symbol library keeps New and Reload together and Place symbol at the opposite end of the toolbar. Editing, duplication and manufacturer assignment sit beside the preview. Right-click a symbol in the tree, list or thumbnails (or press Shift+F10 or the Context Menu key) for commands targeting that revision. The popup sizes to its command rows and stays within the window. The inspector shows revision-management actions for the applicable source and removal state, identifies unsaved detail and category edits, and shares compact command buttons with the cable catalogue. Symbol results have sticky sortable column headings, and the thumbnail view follows the same order. Symbol and cable lists share draggable, keyboard-adjustable column dividers and each remembers its own widths.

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
| Symbol pins | Variable counts, explicit complete terminal mappings, facing/leads, circle/square/triangle/pill markers, draggable identifiers that can be picked up over neighbouring pin markers, exact identifier offsets and shared rendered geometry | No multipart/subset mapping or device-terminal topology editing; labels do not establish connectivity |
| Symbol library | Modeless detached native window, in-app fallback, category→definition→revision tree, search, list/thumbnails, metadata, confirmed deletion, recommendations and bounded previews | One local writable catalogue; restored revision selection, multi-root distribution and global usage review remain extensions |
| Symbol entry points | Library ribbon → Symbols opens browser; Edit opens main-workspace draft; placed-symbol right-click → Edit symbol captures its exact body; Drawing offers Symbol/Existing placement | Browsing never silently chooses an editor body or places an occurrence |
| Symbol revision adoption | Drawing → More… → Review symbol revision for selected same-definition occurrences on one sheet; artwork/pin/mapping/route review, closed commit and exact undo | Explicit adoption only; other occurrences stay pinned. New/replaced pins need existing-terminal mapping; count mismatch is blocked |
| Connections/deletion | Drawing Wire creates conductor+route in one transaction, reviews existing matches, snaps/highlights connectors in green; drawing Delete preserves electrical equipment/conductors | Conductor-first W chooser selects an existing route or creates geometry only; revision-bound diagnostics locate valid unconnected terminals/free ends. Interior orthogonal vertex handles, exact X/Y editing, all-view endpoint review, cable/core assignment/transfers and reviewed spare-core creation are implemented; manual project wire numbers have optional property editing, exact history and v21 storage; explicit extended CSV export retains the legacy formats. Physical colour, exact area and cable-local core marks are implemented with v22/body v4/library v2 storage and explicit physical CSV. Reviewed batch numbering under the [field contract](electrical-fields-and-numbering.md) captures real conductors, preserves/fills or explicitly replaces numbers and validates final-map swaps with one exact undo; waypoint insertion/removal UI also remains incomplete |

## Topology: conductive links and cable construction

The [topology contract](electrical-topology.md) now has implemented device-local fixed internal links, ownership-checked insertion/removal commands and deterministic revision-bound continuity observations ([ADR 0102](decisions/0102-fixed-internal-links-and-continuity.md)). Physical reports retain actual conductor endpoints and expose link memberships separately; an explicit headless link-membership CSV has current/historical variants. Project v23, reusable body v5 and library v3 retain links offline, including independent pinned occurrences and explicit adoption/Make local history. Source-owned equipment/junction/splice classification, captured one-terminal creation and explicit device-inventory CSV are now implemented ([ADR 0103](decisions/0103-reviewed-junction-and-splice-creation.md)). The desktop review chooses real free ends and explicitly approves every affected route removal; it creates no symbol/anchor or replacement wire. Creation and all-view geometry undo together. Classification is preserved through source mapping, adoption, label edits and offline storage. Installed terminal bridges now support scope/exposure-checked membership and removal, captured desktop reviews, independent pinned occurrence mappings/adoption, exact undo and separate revision-checked membership CSV ([ADR 0104](decisions/0104-installed-terminal-bridges.md)). Cable pairs, continuous screens and explicit bonds now have cable-local identities, member/end/privacy validation, exact reviewed history, independent reusable occurrences/adoption, continuity and explicit structure CSV ([ADR 0105](decisions/0105-cable-pairs-screens-and-bonds.md)). The existing cable dialog supports a separate complete construction draft; grouping edits preserve its records and reject invalid transfers. Construction artwork and manufacturer specifications remain extensions; existing-device reclassification and richer junction placement are extensions. The roadmap owns the next implementation slice.

## Hierarchy overview and detail

Sheet-owned hierarchy drawings now reference real occurrences, interfaces and cables with explicit functional focus, numeric origins, detail links and same-terminal continuations ([ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md)). Clicking a cable lists its actual cores/terminations and pair/screen/bond counts, opens exact real core placements or invokes existing cable/endpoint reviews. Overview/detail changes share the same physical model. Guarded return navigation preserves per-sheet cameras/selection and stays outside project undo. Local subsystem creation, device scope movement and terminal exposure/removal use captured commands. Referenced deletion/reorganization rejects; exact layout history and independent pinned occurrence references survive save/reopen and compatible adoption. Atomic complete cable replacement preserves surviving overview references during grouping edits.

This bounded integration uses fixed semantic glyphs and numeric layout. Hierarchy glyphs are separate from generic drawing selection/move/style controls and real terminal anchors; pointer placement/bend handles and durable navigation history remain extensions. Functional focus does not make a sheet the owner of its electrical objects. Project v27 carries drawings/links; electrical body v8/library v6 stay unchanged and reject reusable drawing-bearing content.

## Persistence and lifecycle boundaries

- Project, library and bridge DTOs are separate. Current project readers support through v36 (offline occurrence reference mappings and intent; v35 adds line patterns; v34 adds mirrored schematic representations; v33 adds sheet ellipses; v32 adds cable classification; v31 adds part-bearing reusable electrical bodies; v30 adds cable part declarations and explicit actual-core maps; v29 adds project-local device manufacturer declarations and explicit occurrence mappings; v28 adds immutable connector profiles and sheet-owned live label intent; v27 adds sheet-owned hierarchy drawings/links; v26 adds cable pairs/screens/bonds; v25 adds installed terminal bridges; v24 adds source-owned device classification; v23 adds device-local fixed internal links; v22 adds source-owned physical conductor values; v21 adds project wire numbers and v20 adds sheet-entry schemas/values); nested template v9 carries declarations, and v8 text-format bodies are accepted; rich symbol bodies use nested schema v2, and custom pin marker/identifier offsets require v3/project v19; reflected representations use nested symbol v4/project v34. Nested electrical body v9/library v7 add part declarations and source-owned requirements/maps; body v8/library v6 add cable construction; body v7/library v5 add installed bridges and occurrence maps; body v6/library v4 add classification; body v5/library v3 add fixed internal links; body v4/library v2 retain physical attributes; old bodies/catalogs keep body v3/library v1. Compatible content retains earlier canonical envelopes. These are evolving prototype formats, not a finalized interchange promise. See [ADR 0085](decisions/0085-symbol-connector-graphics-and-identifier-placement.md).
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

Shared device-part mapper verification: **2026-11-29, macOS/aarch64**. All **18 focused Rust tests** and **7 browser workflows** passed. Coverage includes exact occurrence pin/terminal evidence with undisplayed real terminals, checked and unverified declarations, immutable library sources, explicit spares, stale/pinned/invalid guards, exact undo/save/reopen, click/keyboard/drag/reassignment, both library entry points, retained draft/IME behavior, live declaration captions, read-only catalogue references and dark/narrow dialog bounds. The shared graph was extracted into the controls layer; the committed edit and project schemas are unchanged. Commands run:

- `CARGO_BUILD_JOBS=2 cargo test --offline --locked -p ecad-bridge --test manufacturer_parts --test symbol_part_mapping --test manufacturer_library`
- `CARGO_BUILD_JOBS=2 cargo clippy --offline --locked -p ecad-bridge --lib -- -D warnings`
- `CARGO_BUILD_JOBS=2 cargo xtask ui-workflow 'Manufacturer mapping preserves identities' 'Manufacturer drafts survive reload' 'sheet symbol explicitly assigns' 'Reusable symbol part mapper'`
- `CARGO_BUILD_JOBS=2 cargo xtask ui-smoke`
- `npm --prefix apps/desktop run build` and `npm --prefix apps/desktop run format:check`

Browser suites ran sequentially with authorized local loopback access. Initial form tests were adjusted to expand the new secondary sections after adding contacts. Screenshots in `target/ui/device-part-mapping.png` and `target/ui/device-part-mapping-narrow.png` were reviewed. Native interaction and Linux/Windows runtime validation were not run for this UI slice.

Line-style verification: **2026-11-29, macOS/aarch64**. All 33 focused Rust tests (15 line-pattern/artwork/library cases and 18 existing style/default regressions) and all 10 relevant browser workflows passed. The browser checks cover all three editors, default inheritance, saved explicit patterns, undo/redo, continuous hit targets, existing appearance controls, symbol geometry and workspace smoke behavior. Frontend formatting/build, diff checks and links in the changed documentation passed. Commands run:

- `cargo test --offline --locked -p ecad-adapters --test line_patterns --test template_artwork -p ecad-app --test symbol_artwork`
- `cargo test --offline --locked -p ecad-app --test symbol_artwork symbol_line_pattern -- --nocapture`
- `cargo test --offline --locked -p ecad-adapters --test symbol_library symbol_line_patterns`
- `CARGO_BUILD_JOBS=2 cargo test --offline --locked -p ecad-adapters --test style_workflow -p ecad-bridge --test defaults_bridge`
- `npm --prefix apps/desktop run build` and `npm --prefix apps/desktop run format:check`
- `CARGO_BUILD_JOBS=2 cargo clippy --offline --locked --workspace --all-targets -- -D warnings` (passed on the corrected final state)
- `cargo xtask ui-smoke`
- `cargo xtask ui-workflow 'line styles' 'shared appearance choices' 'template appearance composite' 'existing symbol paths and pins' 'drawing defaults validate atomically'`

The browser workflows ran sequentially with authorized loopback access. An initial selector accessibility issue and missing fixture default were corrected; the symbol and template cases reset their backend between tests. `cargo xtask full` was attempted: the first run was stopped during prolonged all-target lint/build contention, and its retry identified the corrected fixture initializer. The aggregate all-target runtime suite, native-host gates and Linux/Windows validation are not claimed complete.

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

Library → Manufacturer parts now opens the independent reusable device/connector catalogue described below. Electrical → Parts and Edit retain the separate project mapping review.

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

Appearance preferences offer White paper, Sepia and Dark paper for drawing sheets and template previews. Sepia uses warm brown grid marks and Dark paper uses silver grid marks, with stronger major divisions in both line and dot modes. The display preference is independent of the interface theme and persists locally.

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
SVG drawing data keep their existing owners. Appearance storage reads version 2 palettes and saves the sheet style with version 3.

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

## Reusable manufacturer library

- [x] Separate immutable device/connector catalogue and strict v1 storage with exact contact identities/capacities, retained publication order and reversible lineage removal.
- [x] Observed-version cooperative publication; conflicts, retained locks and history rewrites reject without replacing the current observation.
- [x] Library/Edit/search entry points and resizable category/list/inspector browser with search, sorting, new declarations, duplication, new revisions and exact project-declaration publication.
- [x] Explicit undoable exact-revision project import; no automatic assignment, requirements, topology or drawing changes. Offline bundled revisions stay pinned.
- [x] Unfinished-field lifecycle guards, composition protection, invalid-value retention and interrupted-edit Revert after webview reload.
- [ ] Detached native manufacturer window, editable user categories, recommendations, external catalogue exchange, cable manufacturer library and catalogue-driven placement.

See [manufacturer library contract](manufacturer-parts.md#reusable-manufacturer-library) and [ADR 0157](decisions/0157-reusable-manufacturer-library.md). Verification on **2026-11-27, macOS/aarch64**:

- `cargo test --offline --locked -p ecad-adapters -p ecad-bridge -p ecad-app --test manufacturer_library --test manufacturer_parts --test action_contract`: **35 passed** (seven new library cases, fifteen existing manufacturer cases and thirteen registry/router cases). This run used `CARGO_TARGET_DIR=apps/desktop/src-tauri/target` to avoid the editor's separate all-target build lock.
- `target/debug/xtask ui-workflow 'manufacturer library' 'Manufacturer mapping' 'Manufacturer drafts' 'workspace ribbon tabs retain bounds' 'engineering ribbon commands open existing' 'Single library entry manages saved bodies'`: **seven passed** against real Rust state. An initial run found the unattached search control; it is now mounted and verified. The existing mapping menu helper now waits for action availability before opening the menu, resolving its combined-run startup race. The catalogue screenshot was visually reviewed.
- `target/debug/xtask ui-smoke`: **three passed**. Browser runs required local loopback access and ran sequentially using the native build cache. The final smoke rerun also passed after the search-control adjustment.
- `target/debug/xtask desktop`: **passed**, including formatting/build, native Clippy and both native host tests. This is host validation, not physical pointer/IME or Windows/Linux acceptance.
- `cargo clippy --offline --locked --workspace --lib -- -D warnings`: passed on the final core implementation using the native build cache.
- `npm run format:check`, `npm run build`, `cargo fmt --all` and `git diff --check`: passed.
- `target/debug/xtask full`: **incomplete**, stopped after more than 21 minutes of build-lock contention and all-target Clippy compilation. Formatting and dependency boundaries passed; do not interpret this as a passed aggregate core test gate. The full `ui` aggregate, scale workload and other operating systems were not run for this slice.

The direct `target/debug/xtask` executable runs the same profiles as `cargo xtask`, bypassing only the outer Cargo build lock.

## Manufacturer library reference information and publishing feedback

- [x] Named required-field diagnostics and focus for manufacturer/order code/source and explicitly declared connector family/keying, with Manual entry provenance for new manual declarations.
- [x] Optional per-revision series with search, sorting and manufacturer-specific series filter.
- [x] Embedded PNG/JPEG reference picture with preview, removal in a new revision, bounded/full image validation, immutable historical data and content deduplication.
- [x] Strict optional v2 details/asset envelope, canonical v1 retention, failed-write/history protection and unchanged project persistence/assignments/BOMs.
- [x] Ordered draft protection during picture loading; bad pictures retain the existing image/fields; undeclared interface inputs stay hidden in the catalogue workspace.

See [manufacturer library](manufacturer-parts.md#reusable-manufacturer-library) and [ADR 0157](decisions/0157-reusable-manufacturer-library.md). Verification on **2026-11-27, macOS/aarch64**:

- `cargo test --offline --locked -p ecad-adapters -p ecad-bridge -p ecad-app --test manufacturer_library --test manufacturer_parts --test action_contract`: **39 passed**. After adding the populated-v1/JPEG upgrade case, `cargo test --offline --locked -p ecad-adapters --test manufacturer_library --test pictures`: **10 passed**. These cover **43 distinct headless cases** across both runs, including required-field messages, strict v1/v2 history, deduplicated embedded PNG/JPEG, failed imports, retained locks, mapping compatibility and exact project undo. Runs used `CARGO_TARGET_DIR=apps/desktop/src-tauri/target` after root checks waited on the editor's Cargo lock.
- `target/debug/xtask ui-smoke`: **three passed** on the final frontend.
- `target/debug/xtask ui-workflow 'manufacturer library' 'Manufacturer mapping' 'Manufacturer drafts' 'Cable library browses nested user categories'`: **six passed** against real Rust state. Coverage includes the screenshot's missing order code/interface details, focus and retained inputs, default manual provenance, series search/filter, invalid-picture retention, exact picture reload, revision-local removal and readable field widths at 960 pixels. The final screenshot was visually reviewed. Browser runs were sequential and used approved loopback access.
- `cargo clippy --offline --locked --workspace --lib -- -D warnings`: passed using the native build cache.
- `target/debug/xtask desktop`: passed formatting/build, native Clippy and both host tests. `cargo fmt --all -- --check`, frontend Prettier/TypeScript/Vite and `git diff --check` also passed.
- Full `full`/`ui` aggregates were not rerun for this follow-up; the earlier bounded full-gate run remains incomplete. No scale, physical native chooser/IME or Windows/Linux acceptance is claimed.

## Manufacturer catalogue organisation and symbol association

- [x] Shared catalogue column visibility/order/width/reset/filter/sort controls with persistent preferences and default Manufacturer/Series/Model/Part number/Connections/Revision columns.
- [x] Grouped manufacturer identity, internal part numbers/details, labelled datasheets, supplier details/order numbers and retained reference photos.
- [x] Global optional connection count and stable reference notes for every part class, distinct from checked contact declarations and actual device topology.
- [x] Exact default-symbol references with retained labels plus fixed typed symbol/2D drawing/3D model references; no automatic representation replacement or CAD import.
- [x] Sheet-symbol part mapping can capture catalogue choices and bundle the exact declaration plus explicit map in one undoable project edit, preserving existing symbol/routes and closed source bodies through catalogue disappearance.
- [x] Strict optional v3 catalogue records with canonical v1/v2 retention, immutable published history and unchanged project schemas.

See [catalogue organisation](manufacturer-parts.md#catalogue-organisation-and-linked-representations) and [ADR 0157](decisions/0157-reusable-manufacturer-library.md). Verification on **2026-11-27, macOS/aarch64**:

- `cargo test --offline --locked -p ecad-adapters -p ecad-bridge -p ecad-app --test manufacturer_library --test manufacturer_parts --test action_contract --test pictures`: **48 passed**, using `CARGO_TARGET_DIR=apps/desktop/src-tauri/target`. A final `cargo test --offline --locked -p ecad-bridge --test manufacturer_library` rerun passed **seven**, including application after the captured catalogue file disappears and exact undo.
- `target/debug/xtask ui-smoke`: **three passed**. `target/debug/xtask ui-workflow 'manufacturer library' 'manufacturer catalogue shares' 'sheet symbol explicitly assigns' 'Manufacturer mapping' 'Manufacturer drafts' 'Cable library column widths' 'Cable library browses nested user categories'`: **eight passed**; the remaining cable workflow timed out loading its page before interaction. Its isolated rerun, `target/debug/xtask ui-workflow 'Cable library browses nested user categories'`, passed, covering **nine distinct affected workflows**. Browser suites ran sequentially with approved local loopback access. The catalogue record screenshot was visually reviewed.
- `cargo clippy --offline --locked --workspace --lib --test manufacturer_library -- -D warnings`: passed. `target/debug/xtask desktop`: passed formatting/build, native Clippy and **two host tests**.
- `cargo fmt --all -- --check`, frontend Prettier/TypeScript/Vite and `git diff --check` passed. Full `full`/`ui` aggregates were not rerun for this slice; the earlier bounded full-gate run remains incomplete. No scale, physical native chooser/IME or Windows/Linux acceptance is claimed.

## Manufacturer inspector pictures and editing

- [x] Reference picture first, with compact overlaid Add/Replace/Remove controls and device/connector placeholders that follow classification changes.
- [x] Collapsible Properties retains the reference slot; editing and invalid-field focus reopen the required groups without modifying saved catalogue data.
- [x] Explicit **Edit manufacturer part** opens an existing part as a new immutable revision, or a reusable copy of a project-only declaration; Revert restores the selected revision and its image. Removed parts require restoration.

Verification on **2026-11-27, macOS/aarch64**:

- `target/debug/xtask ui-workflow 'manufacturer library edits existing'`: **one passed**, covering collapsed-field validation, classification placeholders, actual upload-button file chooser delivery, editing/publication, preserved historical pictures and picture-removal Revert.
- `target/debug/xtask ui-smoke`: **three passed**. `target/debug/xtask ui-workflow 'manufacturer library' 'manufacturer catalogue shares' 'sheet symbol explicitly assigns' 'Manufacturer mapping' 'Manufacturer drafts' 'Cable library column widths'`: **nine passed** against the real Rust host, sequentially with approved loopback access and `CARGO_TARGET_DIR=apps/desktop/src-tauri/target`.
- `npm run build`, `npm run format:check` and `git diff --check` passed. The picture-first layout was visually reviewed at 960 × 640. This slice changes frontend presentation only; full Rust/UI aggregates and native/platform acceptance were not rerun.

## Searchable manufacturer preview grid

- [x] List/Thumbnail controls matching symbol browsing, with a remembered workspace view preference and unchanged catalogue/document storage.
- [x] Exact-revision photo cards, lazy embedded images, device/connector fallbacks and readable manufacturer/series/model/part-number/revision labels.
- [x] Shared search, category/series scope, selection and ordering across views; retained table preferences, separate scroll positions and Arrow/Home/End card navigation. Table column filters apply only in List view, matching symbol behaviour.
- [x] Draft/IME protection across both presentations and bounded layouts at 960 × 640.

Verification on **2026-11-27, macOS/aarch64**:

- `target/debug/xtask ui-workflow 'manufacturer library thumbnail grid'`: **one passed**. The final integrated run of `target/debug/xtask ui-workflow 'manufacturer library' 'manufacturer catalogue shares' 'sheet symbol explicitly assigns' 'Manufacturer mapping' 'Manufacturer drafts' 'Cable library column widths' 'Thumbnail and list views share exact revisions' 'Detached library layout gives searchable'`: **12 passed**, including the preview regression and neighbouring symbol/cable controls.
- `target/debug/xtask ui-smoke`: **three passed**. Browser runs were sequential with approved local loopback access and `CARGO_TARGET_DIR=apps/desktop/src-tauri/target`.
- `npm run build`, `npm run format:check` and `git diff --check`: passed. Normal and compact preview screenshots were visually reviewed. Full Rust/UI aggregates and physical native/platform acceptance were not rerun for this frontend-only slice.

## Collapsed library results and selectable revisions

- [x] Manufacturer results group by definition in List and Thumbnail views; separate duplicates remain distinct. Prefer the selected matching revision, otherwise the newest match. Historical identity and series data stay searchable.
- [x] Manufacturer part and symbol inspectors expose exact revision selectors; symbol category trees show one leaf per definition without revision children. Source collections remain distinct, recommendations and existing project pins remain unchanged.
- [x] Cable search considers historical bodies before grouping and retains a selected matching revision in its single result. The existing Cable revision selector updates the displayed result and fields together.
- [x] Pending edits lock revision selectors; editing/import/placement continue using the explicitly selected exact body. Manufacturer sort ties use readable manufacturer/part numbers before internal keys.

Verification on **2026-11-27, macOS/aarch64**:

- `target/debug/xtask ui-workflow 'Symbol library publishes searchable' 'Thumbnail and list views share exact revisions' 'Detached library layout gives searchable' 'manufacturer library' 'manufacturer catalogue shares' 'Cable library browses nested user categories' 'Cable library column widths' 'sheet symbol explicitly assigns' 'Manufacturer mapping' 'Manufacturer drafts'`: **14 passed**. Coverage includes one result per definition, exact revision switching, historical fields/photos, symbol edit/placement and recommendations, independent duplicates, guarded drafts and explicit project mapping. The symbol-selector screenshot was visually reviewed.
- `target/debug/xtask ui-smoke`: **three passed**. `node --test tests/cable-library.test.mjs` (in `apps/desktop`): **three passed**. Browser suites ran sequentially with approved local loopback access and `CARGO_TARGET_DIR=apps/desktop/src-tauri/target`.
- Frontend build/format and `git diff --check` passed. After eliminating a repeated cable catalogue scan, `target/debug/xtask ui-workflow 'Cable library browses nested user categories'` passed again on the final build. Full Rust/UI aggregates and physical native/platform acceptance were not rerun for this frontend-only slice. The symbol browser remains a cohesive catalogue lifecycle/composition owner above the 500-line review threshold; the revision selector adds no storage or independent mutation path.

## Manufacturer tree scopes and shared compound filters

- [x] Manufacturer category → manufacturer → series → model → part tree with descendant filtering, distinct-definition counts, historical search, keyboard navigation, Project declarations and Removed parts. Separate category/series selectors removed; pending edits lock navigation.
- [x] Shared column predicates combine with AND, global search and tree scope in manufacturer, symbol and cable catalogues. Header × controls and labelled removable chips clear one predicate without changing the others or marking a document/library dirty.
- [x] Predicates remain active and removable in manufacturer/symbol thumbnail views. Sorting/reordering retains filters, hiding a filtered column drops its predicate, and Escape/IME handling stays local to the edited control.
- [x] Shared filter state/control ownership extracted from the catalogue header layout; bounded header overlays retain pane/footer geometry and column resize behaviour.

Verification on **2026-11-27, macOS/aarch64**:

- `target/debug/xtask ui-workflow 'manufacturer library tree descendants' 'Detached library layout gives searchable' 'Cable library browses nested user categories'`: **three passed**, including real manufacturer+series+connection-count conjunctions, child scopes, independent filter removal, thumbnail continuity and composition/draft protection.
- `target/debug/xtask ui-smoke`: **three passed**. `target/debug/xtask ui-workflow 'Symbol library publishes searchable' 'Thumbnail and list views share exact revisions' 'Detached library layout gives searchable' 'manufacturer library' 'manufacturer catalogue shares' 'Cable library browses nested user categories' 'Cable library column widths' 'sheet symbol explicitly assigns' 'Manufacturer mapping' 'Manufacturer drafts'`: **15 passed** on the integrated frontend. Browser suites ran sequentially with approved local loopback access and `CARGO_TARGET_DIR=apps/desktop/src-tauri/target`.
- `npm run build`, `npm run format:check` and `git diff --check`: passed. The tree/compound-filter screenshot was visually reviewed. Full Rust/UI aggregates and physical native/platform acceptance were not rerun for this frontend-only slice.

## Detached manufacturer catalogue window

- [x] Dedicated modeless native manufacturer window with independent remembered/clamped bounds, existing-window refocus and unchanged browser fallback. Reuses the tree, compound filters, list/previews, revision selector and inspector.
- [x] Fourth authenticated window role/session/input slot on the shared controller. Allows manufacturer requests, picture validation and read-only symbol choices; rejects direct project operations and other catalogue mutations.
- [x] Exact, revision-guarded project import reconciles in the drawing window while the catalogue stays open. It is a metadata import rather than a placement request. Publication remains outside project undo.
- [x] Native close/quit and refocus preserve unpublished fields. Background projections skip unfinished edits; pending changes notify peer windows and catalogue queries do not recursively broadcast. Background main snapshots do not reopen or focus the native window.
- [x] Debug native smoke supports manufacturer mode and an optional `ECAD_NATIVE_SMOKE_EXECUTABLE` for an isolated build without replacing a running dev server's executable.

Verification on **2026-11-27, macOS/aarch64**:

- `cargo test --offline --locked -p ecad-bridge --test window_bridge --test manufacturer_window --test manufacturer_library`: **13 passed**, with `CARGO_TARGET_DIR=apps/desktop/src-tauri/target`. Includes role isolation, read-only symbol choices, independent opening/session counters, pending refocus, busy/stale captures, exact import and main-window undo without removing the published catalogue.
- `cargo clippy --offline --locked -p ecad-bridge --test manufacturer_window --test window_bridge -- -D warnings`: passed. `target/debug/xtask desktop` passed formatting/build, native Clippy and **two host tests**. `cargo fmt --all -- --check`, native manifest formatting, frontend Prettier/TypeScript/Vite and `git diff --check` passed.
- `target/debug/xtask ui-smoke`: **three passed**. `target/debug/xtask ui-workflow 'Symbol library publishes searchable' 'Thumbnail and list views share exact revisions' 'Detached library layout gives searchable' 'manufacturer library' 'manufacturer catalogue shares' 'Cable library browses nested user categories' 'Cable library column widths' 'sheet symbol explicitly assigns' 'Manufacturer mapping' 'Manufacturer drafts'`: **15 passed**, sequentially with approved loopback access.
- `CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true npm run desktop:build -- --debug` passed using an isolated `/private/tmp` target after contention with the live dev server. Against that executable, `node tests/native-library-smoke.mjs --manufacturers` and `node tests/native-library-smoke.mjs --cables` (with `ECAD_NATIVE_SMOKE_EXECUTABLE` set) both **passed** in real Tauri/WKWebView sessions. Manufacturer coverage includes visible main drawing, off-screen bounds recovery, pending-draft refocus, OS close/quit protection, publication/import, reopen and clean-checkpoint undo. Logs are `target/native-manufacturer-library-smoke.log` and `target/native-cable-library-smoke.log`; all project/config writes used temporary directories.
- Full Rust/UI aggregate gates were not rerun. Native physical file-picker/IME and Windows/Linux acceptance are not claimed.

## Symbol/manufacturer structural mapping and automatic defaults (2026-11-27)

- [x] Both libraries launch a separate symbol/manufacturer mapper with an exact source selection. The native host adds a fifth authenticated role and independent client session/input slot, captured source/context state and guarded close/quit. Browser fallback uses a separate dialog.
- [x] Vector symbol/photo previews, labelled endpoint buttons and preview pin hits support click or drag links, individual removal and unique exact-reference auto mapping. Require all symbol pins to map distinctly, allow unused part connections, and keep reference notes separate from checked electrical capabilities.
- [x] Generic 2/3/4/8-pin connector sources can have independent maps to multiple parts. Retain map history in catalogue v4, select a profile per exact pair, and independently recommend default symbols and manufacturer parts without rewriting published source revisions.
- [x] New symbol placement captures and assigns its saved default part automatically. All real part connections survive a simplified symbol; device, part bundle/assignment, symbol and anchors commit in one undo transaction. Pointer previews retain the closed source/assignment. Existing-device additional representations preserve their part; existing occurrence mapping remains reassignable.
- [x] Catalogue-only declarations can be selected without inventing checked contacts or electrical ratings. Nonempty real equipment with no checked contacts always carries ContactsUnknown and stays explicitly Unverified. Checked contact declarations retain complete real-terminal maps and non-overridable incompatibility checks.
- [x] Pending mappings guard source editing, save-as and lifecycle replacement; reload recovery requires reverting interrupted fields. The older per-revision Symbol reference remains a mapper preset. Fixed 2D/3D ownership is unchanged. See [ADR 0158](decisions/0158-symbol-manufacturer-mappings.md).

Verification (macOS/aarch64; isolated `/private/tmp/ecad-mapping-target` and `/private/tmp/ecad-mapping-native` caches, cached offline dependencies):

- `CARGO_TARGET_DIR=/private/tmp/ecad-mapping-target CARGO_BUILD_JOBS=3 target/debug/xtask full`: passed dependency boundaries, formatting, warnings-denied all-target Clippy, workspace tests, doctests and warnings-denied rustdoc. Added source-opening/lifecycle tests were also checked with `cargo test --offline --locked -p ecad-bridge --test symbol_part_mapping`: **five passed**.
- Adapter publication/mapping coverage in the full gate includes **12 tests** across `manufacturer_library` and `symbol_part_mappings`: ambiguous auto matching, duplicate/foreign links, source immutability, versioned publication, independent recommendations, selecting an earlier profile, exact round trips and rejecting invalid restored endpoints before creating a destination.
- `target/debug/xtask ui-smoke`: **three passed**. The affected neighbour run passed **14 workflows**; its two fixture assumptions were corrected (five built-in choices and exact part reselection) and `target/debug/xtask ui-workflow 'Reusable symbol part mapper' 'Thumbnail and list views share exact revisions'`: **two passed**. New mapping coverage includes click/drag links, unused connections, mapped automatic placement and opening subsequent reassignment. The browser screenshot was visually reviewed.
- `target/debug/xtask desktop`: passed frontend format/build and separate host format, warnings-denied Clippy and **two host tests**. `CARGO_TARGET_DIR=/private/tmp/ecad-mapping-native CARGO_NET_OFFLINE=true npm run desktop:build -- --debug` built the standard Tauri executable. `ECAD_NATIVE_SMOKE_EXECUTABLE=/private/tmp/ecad-mapping-native/debug/ecad-desktop node apps/desktop/tests/native-library-smoke.mjs --mapping`: **passed on Darwin/arm64**, including real detached creation, preselection, source queries, unsaved-close feedback, map publication, visible save controls and normal closure. Log: `target/native-mapping-library-smoke.log`.
- The full `target/debug/xtask ui` gate was attempted: bridge tests and frontend format/build passed; the broad browser run encountered failures outside the mapper and was stopped. `target/debug/xtask ui-workflow 'mixed selection uses applicable subsets'` independently reproduces its first failure without opening a library: the fixture tries filling a text-colour input inside a collapsed property section. This batch does **not** claim a passing full UI aggregate or native Windows/Linux validation. Detailed logs are retained under `target/verification/symbol-part-mapping/`.

### Schematic symbol mirroring verification (2026-11-28)

- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target cargo test --offline --locked -p ecad-adapters --test symbols`: **19 passed**, including both mirror axes, owned-anchor deduplication, complete and boundary routes, fixed-origin changes, overflow rejection, exact undo/redo, schema downgrade rejection, old-byte compatibility and mixed ellipse/standalone-anchor save/reopen.
- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target cargo test --offline --locked -p ecad-bridge --test symbol_adoption --test transform_bridge`: **eight passed**, including preview/commit agreement, retained reflection through explicit revision adoption and offline reopen, plus existing closed-proposal guards.
- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target target/debug/xtask ui-workflow 'place device and repeat representation' 'mirror controls preserve route identity' 'R previews an explicit pivot'`: **three passed** with the real Rust host. Placement now exercises symbol mirroring, axis switching, preview/commit agreement, undo/redo and v34 save/reopen. The resulting screenshot was visually reviewed.
- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target target/debug/xtask ui-smoke`: **three passed**. Browser execution required local loopback access; the initial sandboxed attempt could not bind its server and was rerun with that access.
- `npm run build`, focused Prettier checks and `git diff --check`: **passed**. The production bundle retains its existing size advisory.

`CARGO_TARGET_DIR=/Users/andrew/dev/Rust/ECAD/apps/desktop/src-tauri/target target/debug/xtask desktop`: **passed** frontend formatting/build, native formatting, warnings-denied all-target Clippy and two macOS/aarch64 host tests.

`target/debug/xtask full` passed dependency boundaries, formatting and warnings-denied all-target workspace Clippy. The subsequent broad test-executable rebuild was stopped before the full Rust test suite, doctests and rustdoc completed; this change does **not** claim a completed full gate. Earlier attempts waited on the running desktop app’s build cache; completed feature and desktop checks used the available cache separately. The full `ui` aggregate was not run.

Broad-check logs are retained under `target/verification/schematic-mirroring/`. No native physical-input or Windows/Linux runtime validation is claimed.

### Complete wired assembly dragging verification (2026-11-28)

- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target cargo test --offline --locked -p ecad-adapters --test symbols`: **21 passed**, including new whole-assembly selections, mirrored representations, body/pin/wire references, exact common offsets, one-step undo/redo and rejection of partial or foreign references.
- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target cargo test --offline --locked -p ecad-bridge --test symbol_adoption --test move_bridge --test transform_bridge`: **15 passed**. The new bridge regression dispatches the registered Move action for a complete symbol/pin/wire selection, grabs its wire and verifies exact preview/commit/undo agreement.
- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target cargo test --offline --locked -p ecad-adapters --test layout_workflow`: **15 passed** after updating two existing assertions to the more specific uncarried-wire error. `CARGO_TARGET_DIR=apps/desktop/src-tauri/target cargo test --offline --locked -p ecad-app --test action_contract`: **13 passed**.
- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target target/debug/xtask ui-workflow 'place device and repeat representation'`: **passed** with the new real enclosure-selection regression. It confirms seven selected representations, owned pins and a wire; real DOM hit testing verifies dragging each of a symbol body, an exposed wire section and an owned pin. Every member moves by the same offset, retained bends/reflections survive and one Undo/Redo restores exact scenes. The screenshot `target/ui/wired-group-drag.png` was visually reviewed. Initial fixture failures came from unrelated demo wire hit strokes and a covered wire leg; the fixture now removes unrelated wires and finds an exposed section through real pointer hit testing.
- Neighbour workflows passed through `target/debug/xtask ui-workflow`: `move group previews connected routes`, `mirror controls preserve route identity`, `object drag preserves selected group`, and `Wire segment and vertex dragging`. Browser suites ran sequentially with loopback access and `CARGO_TARGET_DIR=apps/desktop/src-tauri/target`.
- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target target/debug/xtask ui-smoke`: **three passed**. `node --test tests/arrangement-guidance.test.mjs` from `apps/desktop`: **six passed**. `npm run build`, affected-file Prettier checks, Rust formatting and `git diff --check`: **passed**.
- `CARGO_TARGET_DIR=apps/desktop/src-tauri/target cargo clippy --offline --locked -p ecad-app -p ecad-bridge -p ecad-adapters --lib -- -D warnings`: **passed**. Full workspace/UI/native aggregate gates and physical native-input validation were not rerun for this bounded selection/gesture fix; no persistence schema or geometry algorithm changed.

### Parallel-wire bend spacing verification (2026-11-28)

All Cargo and browser checks below used `CARGO_TARGET_DIR=apps/desktop/src-tauri/target` with cached dependencies. Browser suites ran sequentially with local loopback access.

- `cargo test --offline --locked -p ecad-adapters --test parallel_wire_spacing --test layout_workflow --test symbols`: **45 passed** (nine spacing regressions, 15 layout contracts and 21 symbol/ownership/history contracts). Spacing coverage includes 16 combinations of axis, ordered A/B direction, bank direction and displacement; moving either bank; small offsets; nonuniform pitch; recovery from existing overlap; reversing a turn; retaining already-clear authored lanes, free paths and complex detours; rigid complete-group translation; unrelated views; full-span integer coordinates; insufficient-room/overflow rejection and exact transaction rollback with redo retained. Save/reopen and exact undo/redo preserve conductor, anchor, appearance and source identities.
- `cargo test --offline --locked -p ecad-bridge --test move_bridge --test symbol_adoption --test transform_bridge`: **15 passed**, covering the existing closed-proposal, movement/snap, symbol-revision and exact projection/history contracts.
- `target/debug/xtask ui-workflow 'place device and repeat representation' 'Wire segment and vertex dragging' 'move group previews connected routes'`: **three passed**. The placement workflow now includes a real three-pin connector drag: its transient fan matches the committed paths, the top/middle/bottom bends use 20/10/0 mm offsets for a 10 mm pitch, electrical conductor IDs remain exact and Undo/Redo restores complete scenes. The final screenshot `target/ui/parallel-wire-spacing.png` was visually reviewed. The accompanying enclosure/group and individual segment/vertex drag workflows remain passing.
- `target/debug/xtask ui-smoke`: **three passed**, including the production frontend build. The existing bundle-size advisory remains.
- `cargo clippy --offline --locked -p ecad-adapters --test parallel_wire_spacing -- -D warnings` and `cargo clippy --offline --locked -p ecad-domain -p ecad-app -p ecad-adapters -p ecad-bridge --lib -- -D warnings`: **passed**. Rust formatting, affected browser-file Prettier checks and `git diff --check`: **passed**.

The full workspace/UI/native aggregate gates, physical native input, broad obstacle routing and scalability sweeps were not run for this slice. No storage schema, action inventory, connectivity or external-library behavior changed. This bounded policy applies to matching parallel orthogonal banks in simple corridors; it does not claim separation from arbitrary unrelated drawing obstacles or automatic rewrites of complex authored detours.

### Straight connector exits in parallel fans (2026-11-28)

Generated bend channels now include a 5 mm straight departure and reserve at least 5 mm of straight approach at the other bank. A three-wire 10 mm-pitch fan therefore uses 25/15/5 mm departure lengths. Existing fans whose shortest leg turns on the connector are repaired on a subsequent individual device move, merging neighbouring channel allocations as needed to retain their clearance. Rigid complete-group translation and already-compliant authored lanes remain exact.

Verification used `CARGO_TARGET_DIR=apps/desktop/src-tauri/target` with offline/cached dependencies:

- `cargo test --offline --locked -p ecad-adapters --test parallel_wire_spacing --test layout_workflow --test symbols`: **47 passed**. The spacing suite now contains 11 regressions, including legacy-fan escape repair, minimum straight segments at both banks, a corridor that fits exactly, a corridor short by 1 µm, all directions/axes and exact undo/rollback.
- `target/debug/xtask ui-workflow 'place device and repeat representation' 'Wire segment and vertex dragging' 'move group previews connected routes'`: **three passed** with loopback access. The real three-pin drag now asserts 25/15/5 mm lead-ins and complete preview/commit/undo/redo agreement. `target/ui/parallel-wire-spacing.png` was visually reviewed.
- `cargo clippy --offline --locked -p ecad-adapters --test parallel_wire_spacing -- -D warnings` and `cargo clippy --offline --locked -p ecad-domain -p ecad-app -p ecad-adapters -p ecad-bridge --lib -- -D warnings`: **passed**. Rust formatting, affected-file Prettier checks and `git diff --check`: **passed**.

- `target/debug/xtask ui-smoke`: **three passed**, including the production frontend build. Browser suites ran sequentially; the existing bundle-size advisory remains.

Full workspace/UI/native aggregate gates and physical native-input validation were not rerun for this bounded fan-layout extension. It retains the local simple-corridor scope documented in ADR 0161; no schema, electrical identity or action inventory changed.

### Measurement-unit presentation audit (2026-11-28)

- [x] Generic inspector length labels and values agree with the selected mm/in/µm preference. Read-only positions and route vertices use exact structured coordinate strings from the bridge, including full-width signed integer values.
- [x] Hierarchy layout controls and before/after summaries, connector profile paths/contacts, legacy connector import scale, saved-template sizes, template revision paper summaries and grid validation use the shared unit boundary. Shared field wrappers preserve dynamic visible/accessibility captions. Validation guidance no longer asks users to enter internal integer micrometres in converted fields.
- [x] Unit changes update mounted captions, values and descriptions without document mutations; untouched rounded inch values retain their exact canonical coordinates. Canonical bridge values, persistence, historic source/provenance and physical conductor gauge units retain their separate contracts.

Verification used `CARGO_TARGET_DIR=apps/desktop/src-tauri/target` with cached/offline dependencies; browser suites ran sequentially with local loopback access.

- `cargo test --offline --locked -p ecad-bridge --test document_bridge --test inspector_drafts --test connection_labels --test hierarchy_drawing`: **18 passed**, including the extended full-range coordinate projection regression.
- `target/debug/xtask ui-workflow 'inspector lengths and read-only positions' 'shared coordinate paths' 'length conversion is exact' 'Hierarchy layout review' 'Connection labels create a real seven-terminal' 'Connection labels review legacy geometry' 'Shared saved-template chooser' 'template cell caption and content formats'`: **eight passed**. New regressions cover live mm/in/µm inspector captions/values/accessibility, unchanged scene/revision, exact retained inch coordinates and multi-path editing. The hierarchy regression now uses mm and verifies saved canonical coordinates and undo/redo. An initial new assertion compared revision objects by reference; it was corrected to compare their contents.
- `target/debug/xtask ui-smoke`: **three passed**, including the TypeScript/production Vite build. The existing bundle-size advisory remains.
- `cargo clippy --offline --locked -p ecad-bridge --lib -- -D warnings`, Rust formatting, affected-file Prettier checks and `git diff --check`: **passed**.

Full workspace/UI/native aggregate gates and physical native-input validation were not rerun for this presentation slice. No persistence schema, document geometry or action/command dispatch contract changed.

### Delete electrical objects and refresh tree identities (2026-11-28)

- [x] Delete/Backspace now removes complete equipment and whole conductors from the real project, including their dependent representations across views. Their actual device/terminal/wire tree entries disappear. One Undo restores exact identities, terminations, numbering, mappings, cable construction and drawing geometry; Redo repeats the same deletion.
- [x] Device/cable/conductor context menus expose Delete from project, including equipment retained by earlier drawing-only deletions. The distinct unbound Remove from drawing action retains electrical objects and is available through Edit, object/group context menus and command search. Both use shared captured action eligibility and the central dispatcher.
- [x] Selected wire sections retain their existing electrical-cut behavior. Unsupported partial pin selections and pinned-instance ownership reject coherently. Cable core deletion retains surviving cores/construction/requirements and clears invalidated complete part selections; library definitions are retained. See [ADR 0162](decisions/0162-project-object-deletion.md).

Verification uses `CARGO_TARGET_DIR=apps/desktop/src-tauri/target` with cached/offline dependencies. Browser suites run sequentially with loopback access. Final integrated results are recorded below.

- `cargo test --offline --locked -p ecad-adapters --test electrical_delete --test connection_authoring -p ecad-app --test action_contract -p ecad-bridge --test wire_authoring --test explorer_bridge`: **51 passed** on the final state (nine new deletion cases, three drawing/connection cases, 13 action contracts, 24 bridge wiring/history cases and two explorer cases). Coverage includes actual tree-object removal, other-view/repeated mirrored placements, connected cables/spares, surviving screen identities, invalidated manufacturer mapping cleanup with retained requirements, pinned rejection, nested interfaces, text focus, stale actions, save/reopen and exact Undo/Redo. Routing fixtures that deliberately retain conductors now use Remove from drawing explicitly.
- `target/debug/xtask ui-workflow 'electrical explorer menus preselect' 'Delete and Backspace remove project objects' 'additive picking preserves the group' 'page clicks and context menus' 'Wire segment and vertex dragging'`: **five passed**. Real Delete removes the symbol/device/terminal/wire identities from drawing and tree, Undo restores them, drawing-only removal preserves equipment, and a retained device can be deleted from the electrical tree context menu and restored exactly. The neighbouring menu test now checks End against enabled commands, including an unavailable Locate command for unplaced equipment. An initial run also exposed missing availability-query registration for the new drawing-only action; the shared Rust query now includes it.
- `target/debug/xtask ui-smoke`: **three passed**, including the production TypeScript/Vite build. The existing bundle-size advisory remains. Browser suites ran sequentially.
- `node --test tests/electrical-context-menu.test.mjs tests/physical-trace.test.mjs tests/arrangement-guidance.test.mjs` from `apps/desktop`: **21 passed**. Affected-file Prettier, Rust formatting and `git diff --check`: **passed**.
- `target/debug/xtask full` passed dependency boundaries, formatting and warnings-denied all-target workspace Clippy. The all-target Rust suite compiled and **75 tests across 13 executables passed** before its slow sequential executable run was deliberately interrupted. The full aggregate, remaining workspace tests, doctests and rustdoc therefore remain **incomplete**, not passing. The log is `/tmp/ecad-delete-full.log`. No completed full `ui`/`desktop` aggregate, physical native input or Windows/Linux runtime validation is claimed for this slice. The final focused tests above were run independently on the integrated state.

### Empty subsystem deletion follow-up (2026-11-28)

The remaining “Sensor assembly” entry was an empty functional subsystem, not a stale device representation. Explicit empty subsystem targets now support Delete from project in the electrical tree and the shared Delete action. Selected children are removed before selected parents; hierarchy scope layouts, node placements and detail links are removed coherently. Undo/Redo restores the exact container, parent and affected layouts. Nonempty containers retain equipment/interface/cable guards, and pinned ownership/local ancestry remain protected. Functional ancestors are retained unless explicitly selected, so intentional empty organisation is not silently discarded.

Verification used `CARGO_TARGET_DIR=apps/desktop/src-tauri/target` with cached/offline dependencies:

- `cargo test --offline --locked -p ecad-adapters --test electrical_delete --test connection_authoring -p ecad-app --test action_contract -p ecad-bridge --test wire_authoring --test explorer_bridge --test hierarchy_drawing`: **64 passed** across seven executables, including 12 deletion regressions. New coverage reproduces the empty Sensor assembly after device deletion, scoped hierarchy-layout cleanup, child-before-parent deletion, exact persistence/Undo/Redo, nonempty rejection and selected pinned subsystem rejection. Both adapter and bridge hierarchy suites run because they share the selected test target name.
- `target/debug/xtask ui-workflow 'empty subsystem containers' 'Delete and Backspace remove project objects' 'electrical explorer menus preselect'`: **three passed**. The new browser workflow checks the nonempty disabled reason, deletes the sensor, removes its empty assembly through the real tree menu, verifies the parent survives and the drawing stays exact, then checks Undo/Redo and restored tree identities.
- `target/debug/xtask ui-smoke`: **three passed**, including the production build; the existing Vite bundle-size advisory remains. Browser suites ran sequentially with loopback access.
- `cargo clippy --offline --locked -p ecad-app -p ecad-bridge --lib -p ecad-adapters --test electrical_delete -- -D warnings`, Rust formatting, affected-file Prettier checks and `git diff --check`: **passed**.

The previously recorded incomplete full aggregate was not rerun for this bounded extension using the existing subsystem-removal command. No schema, action ID, native-host surface or keyboard binding changed. Physical native input and Windows/Linux runtime checks remain unverified.

### Alt-click multi-wire segment nudging (2026-11-28)

- [x] Alt-click toggles original orthogonal spans into a transient group across one or more routes. Dragging a selected span applies one common offset; adjacent mixed-orientation spans share their corner once. Fixed pins receive local elbows and free ends follow their incident selected spans. Parallel supporting-line gaps remain unchanged.
- [x] Reuse the registered Edit wire path action for drag and shared numeric X/Y offsets. Exact route/span capture, same-view validation, closed proposals, shared monotonic commit input and exact one-step Undo/Redo remain authoritative in Rust. Simplification follows complete original-index processing; no-op proposals retain authored geometry/revision/redo.
- [x] Selected spans have explicit overlays/counts. Escape cancels a drag and retains its group; a second Escape clears it. Revision/sheet/geometry changes clear stale indices. Whole-object electrical Delete/Remove/layout operations are disabled for this context; traditional single-section cutting remains separate. No document schema, new action ID or keyboard binding is introduced. See [ADR 0163](decisions/0163-multi-wire-segment-nudging.md).

Verification used `CARGO_TARGET_DIR=apps/desktop/src-tauri/target` and cached/offline dependencies; browser suites ran sequentially with loopback access:

- `cargo test --offline --locked -p ecad-adapters --test route_segment_groups --test route_workflow --test layout_workflow -p ecad-app --test action_contract -p ecad-bridge --test wire_authoring --test move_bridge --test transform_bridge`: **87 passed** at that run (six initial group cases, 15 layout, 17 route, 13 action, 26 bridge wiring/group cases, six move and four transform cases). The subsequent `cargo test --offline --locked -p ecad-adapters --test route_segment_groups`: **seven passed** after adding 32 axis/reversal/sign/terminal-span equivalence cases against the existing single-span edit, and strengthening exact no-op redo retention. There are **88 passing tests across those final focused suites**. Group tests cover spacing, adjacent and disjoint spans, fixed/free ends, authored collinear points, overflow, invalid indices/modes/views, forged target sets, token revocation, lifecycle/stale guards, one transaction, save/reopen and exact Undo/Redo.
- `target/debug/xtask ui-workflow 'Alt-click wire segments nudge together'`: **passed** with toggling, unchanged document during selection/previews, Delete protection, a delayed final drag preview, all three committed paths, retained pins/identities/spacing, exact Undo/Redo, cancelled-drag group retention, Escape clearing and numeric group offsets. The final combined neighbour run also passed this workflow, `a second wire click isolates one section`, `object drag preserves selected group` and `move group previews connected routes`. Its single-wire workflow timed out in unrelated symbol-picker setup; `target/debug/xtask ui-workflow 'Wire segment and vertex dragging'` **passed** on an independent rerun. The screenshot `target/ui/multi-wire-nudge.png` was visually reviewed.
- `target/debug/xtask ui-smoke`: **three passed**, including TypeScript/Vite production build. The existing bundle-size advisory remains. Initial gesture-fixture schema flags and cancellation selection retention were corrected during iteration; Undo/Redo follow-up selection waits for the frontend to finish, rather than only checking server state.
- `node --test tests/wire-route-guidance.test.mjs tests/arrangement-guidance.test.mjs tests/electrical-context-menu.test.mjs` from `apps/desktop`: **26 passed**. `node --test --test-name-pattern='Exact position keeps native' tests/path-guidance.test.mjs`: **one passed**. An initial broader run of `path-guidance.test.mjs` failed three existing primitive-shape cases because its VM imports omit the committed `PrimitiveDimensions` dependency; the primitive implementation/control and that test file were unchanged. These failures are not claimed fixed, and no passing full frontend aggregate is claimed.
- `cargo clippy --offline --locked -p ecad-domain -p ecad-app -p ecad-bridge --lib -p ecad-adapters --test route_segment_groups -- -D warnings`, Rust formatting, affected-file Prettier and `git diff --check`: **passed**.

Full workspace/UI/native aggregate gates, physical native modifier/drag input and Windows/Linux runtime validation were not rerun. The prior incomplete full-gate result remains recorded. This feature edits active-view geometry and does not claim global obstacle avoidance or automatic separation from unrelated routes.

### Symbol/MFP assignment tidy-up — 2026-11-29

Implemented the [agreed assignment boundary](symbol-mfp-assignment-plan.md) and
[ADR 0166](decisions/0166-reference-only-part-assignment.md). Both mappers share a
compact reference control, with Automatic for new pairs and a graph only in
Custom. Schematic and symbol-library targets are fixed. Occurrence evidence wins
over reusable maps; otherwise a captured saved library pair is reused. The
symbol tree exposes assigned MFPs, and its inspector manages the default part.
Requirements, source editing, BOM/findings and acknowledgement controls are
removed from this action. Future label/pinout association is deferred.

Project v36 saves mode, exact reference snapshots and actual-terminal bindings;
library v5 adds Automatic intent while legacy maps retain Custom. The localized
command restores electrical state and reference evidence together. The obsolete
occurrence graph adapter and requirement-form component were removed.

Verification on macOS/aarch64:

- `cargo check --offline --locked --workspace` passed during implementation.
- Focused iteration used `CARGO_BUILD_JOBS=2 cargo test --offline --locked -p ecad-bridge --test symbol_part_mapping -p ecad-adapters --test symbol_part_mappings --test manufacturer_parts`. Adapter manufacturer tests (11), adapter mapping tests (5), and legacy bridge manufacturer tests (5) passed. New fixture errors in the symbol-mapping target were corrected.
- The final compiled `apps/desktop/src-tauri/target/debug/deps/symbol_part_mapping-f71021635d936cc6` ran with a terminal and **8/8 passed**, including v36 offline snapshots, strict downgrade/null rejection, exact mode undo/redo, undrawn terminals and native role permissions.
- `npm run build`, `npm run format:check`, and `node --test tests/automatic-preview.test.mjs tests/electrical-context-menu.test.mjs tests/workspace-navigation.test.mjs` passed (18 unit tests). The named-view test mock now includes the existing shared close-button helper. Browser navigation has a separate 30-second allowance; interaction waits are unchanged.
- `cargo xtask ui-workflow 'Reusable symbol part mapper' 'sheet symbol explicitly assigns' 'Manufacturer mapping presents only' 'Symbol library publishes searchable'` passed all four workflows before the final reusable-map handoff. The same runner through `target/debug/xtask`, with `CARGO_TARGET_DIR=apps/desktop/src-tauri/target`, subsequently passed eight neighboring mapping/catalogue workflows; the extra reusable-map case hit a navigation timeout before opening the app.
- A complete workspace all-target Clippy pass and an initial `target/debug/xtask desktop` run passed. Final `cargo xtask full`, `target/debug/xtask ui`, and `target/debug/xtask desktop` attempts were stopped after repeated executable startup stalls. Several test-listing processes timed out before entering their harness after 240 seconds. These final aggregate gates are **not claimed as passing**.
- `target/debug/xtask ui-smoke` initially built the frontend but its Rust host failed to listen within 90 seconds. The final run with `CARGO_TARGET_DIR=apps/desktop/src-tauri/target ECAD_UI_STARTUP_TIMEOUT_MS=300000` passed all three smoke workflows. The final affected-workflow retry used the supported `ECAD_UI_STARTUP_TIMEOUT_MS=300000` and passed both mapping workflows, including the added saved-custom-map handoff from the library to a generic schematic occurrence. No native interaction or Windows/Linux validation is claimed.

Detailed local logs are under `target/assignment-*.log`; light/dark and narrow
previews are under `target/ui/device-part-*.png` and
`target/ui/symbol-assigned-part.png`. Test listing was used only to investigate
startup delays and is not counted as test execution.

### MFP library browsing from assignment — 2026-11-29

The mapping field now offers **Browse MFP library…** using the existing
`ManufacturerLibraryTree` and `ManufacturerResults` controls: manufacturer,
series/model facets, searchable columns, filters, sorting and list/thumbnail
views. Select MFP returns an exact captured revision; Cancel preserves the current
part and pin links. Both the reusable symbol mapper and the schematic mapper use
this chooser. It has no source-authoring or publication actions and does not
change the target symbol. Schematic reviews capture series and revision labels
alongside their existing source records/pictures; browsing performs no new library
query or document edit. Keyboard confirmation is confined to the chooser, and
replacing/locking its owner invalidates pending selection callbacks.

Verification:

- `CARGO_BUILD_JOBS=2 cargo check --offline --locked -p ecad-bridge --lib` passed.
- `CARGO_BUILD_JOBS=2 cargo test --offline --locked -p ecad-bridge --test symbol_part_mapping` passed all 8 cases, including captured catalogue series/revision metadata.
- `CARGO_BUILD_JOBS=2 cargo clippy --offline --locked -p ecad-bridge --lib -- -D warnings` passed.
- `npm run build`, `npm run format:check`, workspace Rust formatting and `git diff --check` passed.
- With `CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=apps/desktop/src-tauri/target ECAD_UI_STARTUP_TIMEOUT_MS=300000`, `target/debug/xtask ui-workflow 'Reusable symbol part mapper' 'sheet symbol explicitly assigns' 'manufacturer library tree descendants'` passed all 3 workflows. Coverage includes model/series search, thumbnails, cancellation, nested keyboard confirmation, fixed symbol identity, mapping history and neighboring library filters. An initial run was interrupted by live frontend source replacement; the final run passed without source edits.
- With the same environment, `target/debug/xtask ui-smoke` passed all 3 workflows.

The chooser preview is `target/ui/mfp-library-picker.png`; workflow, smoke and
Clippy output is retained in `target/mfp-library-picker-*.log`. Native host code,
project persistence and committed electrical commands are unchanged in this slice.


### Connector and cable view direction — 2026-11-30

The agreed [connector/cable contract](electrical-topology.md#connectors-and-cable-attachments)
and [delivery sequence](roadmap.md#connector-and-cable-views) now distinguish
named equipment ports and standalone connectors, single cable attachments,
expanded contact presentations and shared wiring across sheets. Fresh core maps
default to unique exact references (1 → 1, 2 → 2); Custom remains available.
Explicit unused contacts and unresolved drafts stay distinct. Existing device,
terminal, conductor and cable identities remain authoritative; no extra BOM
objects or duplicate drawing-owned wiring are introduced by the design.

This update records product/architecture direction only. Runtime connector groups,
group attachment points and explicit no-connect states are not implemented yet.
Existing whole-device/subsystem cable overviews and pin-level representations
remain the working foundation. Local documentation links and diff formatting were
checked; no application tests were run for this documentation-only change.


### Connector symbols and shared cable views — 2026-11-30

The first runtime slice supersedes the planning-only status above:

- Normal symbol definitions support individual terminals or a single cable
  attachment, with 2/3/4/8-contact presets in the symbol library. Fresh standalone
  placements create real contacts; existing-device placements select a named group.
- **Electrical → Cables → Connectors** declares equipment ports from detailed
  symbols, creates/depicts cables between actual connectors, and edits explicit
  unused contacts. Automatic matches exact local references by default; detailed
  sheets can define custom core terminations using existing wiring tools.
- The overview and detailed symbols reuse actual device/terminal/cable/conductor
  identities. A/B, offline storage, source ownership and exact undo are retained.
  Drawing removal preserves the cable; physical deletion cleans its depictions.
- Simple connector MFP assignment uses the existing MFP library picker without
  contact mapping. Equipment-port references remain separate from equipment BOM
  selections; unknown mapping data remains Unverified.
- Initial overview lines followed symbol origins directly; authored cable bends are
  now covered by decision 0169. Multi-port artwork, mating relationships, reusable
  pinout integration and explicit spare core-end declarations remain later work.
  See decision 0167.

Verification on macOS/aarch64:

- `cargo test --offline --locked -p ecad-adapters --test connectors`: 10 passed.
- `cargo test --offline --locked -p ecad-bridge --test symbol_part_mapping`: 9 passed.
- `cargo clippy --offline --locked --workspace --lib -- -D warnings`: passed.
- `npm run build`, `npm run format:check`, `cargo fmt --all -- --check` and
  `git diff --check`: passed.
- `xtask ui-smoke`: all 3 workflows passed. Focused browser workflows passed for
  cable connector symbols, reusable symbol/MFP mapping, schematic MFP selection,
  and repeated existing-device placement. The mapper fixture now places its two
  symbols apart so pointer targeting does not depend on random identity order.
- Core and bridge checks used the existing desktop target cache. The broad
  `xtask full` attempt waited behind the IDE's concurrent Cargo workspace check;
  no full-suite pass is claimed. The native `xtask desktop` attempt passed
  frontend formatting/build and native Rust formatting, then stalled in the
  desktop Clippy phase. Both broad attempts were stopped; native/all-target
  validation and the full `xtask ui` suite remain unverified. The IDE check was
  left running.

Logs: `target/connector-core-final.log`, `target/connector-bridge-tests.log`,
`target/connector-clippy-lib.log`, `target/connector-ui-final.log`,
`target/connector-ui-smoke.log`, `target/connector-ui-mapping.log`,
`target/connector-ui-neighbours.log`, `target/connector-full.log` and
`target/connector-desktop.log`. Failed intermediate browser attempts remain in
neighbor logs; the final mapper and connector rerun passed together. Screenshot:
`target/ui/cable-connectors.png`.

### Contextual cable drawing — 2026-11-30

The Wire tool now recognizes cable attachment symbols contextually. Source and
destination clicks, port halos and live previews replace mandatory endpoint
selection in the connector dialog. The dialog remains available for exact choices
and unused-contact editing. Pointer-created cables use the same automatic reference
mapping, real identities and localized undo as explicit connector edits. Reusing an
attached pair keeps its actual cable/core map. Empty space cannot terminate a
collapsed cable attachment; individual wires retain their existing behavior.
Every preview update invalidates the previous cable proposal. Cancellation,
stale/replayed tokens and mixed cable/pin targets cannot create unintended wiring.
Cable-to-detailed-symbol fan-out remains future work, with a contextual explanation
at mixed targets. See decision 0168.

Verification on macOS/aarch64, using the existing desktop Cargo target cache:

- `cargo check --offline --locked --workspace`: passed.
- `cargo test --offline --locked -p ecad-bridge --test cable_drawing`: 5 passed
  (pointer preview/commit, stable IDs and reuse, cancellation, invalidation,
  mixed target rejection, nearby targets and view scope).
- `cargo test --offline --locked -p ecad-bridge --test wire_authoring`: 26 passed.
- `cargo clippy --offline --locked --workspace --lib -- -D warnings`: passed.
- `npm run build`, `npm run format:check`, `cargo fmt --all -- --check` and
  `git diff --check`: passed.
- `xtask ui-workflow 'Cable connector symbols'`: passed with actual source and
  destination canvas clicks, live feedback, cancellation and detailed contacts.
- Neighbor workflows passed for real-pin wiring, pin magnets, floating-end joins
  and blocked cable branches. `xtask ui-smoke`: all 3 workflows passed.

Logs: `target/draw-cable-target-tests.log`, `target/draw-cable-final-tests.log`,
`target/draw-cable-final-clippy.log`, `target/draw-cable-ui.log`,
`target/draw-cable-neighbours.log`, `target/draw-cable-smoke.log`,
`target/draw-cable-format.log` and `target/draw-cable-build.log`.
The earlier full/native gate limitations remain; these focused checks do not
establish cross-platform native acceptance.

### Cable path editing — 2026-11-30

Cables drawn between collapsed connector symbols support authored orthogonal bends,
span drags, interior bend handles, exact segment/bend coordinates and section
collapse through the existing wire path controls. Pointer previews retain original
indices/revisions and invalidate old proposals. Cable/core identity, A/B attachment
and contact maps remain unchanged. Paths belong to their drawing view; connector
movement adjusts local ends, common group translation carries all vertices, and
reflection of both symbols transforms the whole path. Exact layout snapshots include
all affected cable depictions. Save/reload preserves authored points under project
schema 38; legacy direct depictions remain readable, and downgraded or malformed
path payloads reject. See decision 0169. Fan-out and multi-cable span group editing
remain future work.

Verification on macOS/aarch64, with `CARGO_BUILD_JOBS=2` and
`CARGO_TARGET_DIR=apps/desktop/src-tauri/target`:

- `cargo test --offline --locked -p ecad-domain --lib`: 6 passed.
- `cargo test --offline --locked -p ecad-adapters --test connectors --test symbols`:
  15 connector and 21 symbol tests passed, including 5 cable-path regressions.
- `cargo test --offline --locked -p ecad-bridge --test cable_drawing --test wire_authoring`:
  7 cable and 26 wire tests passed, including closed path previews, invalidation,
  drag offsets, exact coordinates, collapse, history and reload.
- `cargo test --offline --locked -p ecad-adapters --test layout_workflow`:
  15 passed (run with the neighboring geometry tests).
- `cargo test --offline --locked -p ecad-adapters --test route_workflow --test route_segment_groups --test placement_workflow --test transform_workflow`:
  passed: routes 17, segment groups 7, placement 11, transforms 13.
  The old route-only placement assertion now expects
  the existing `UncarriedRoute` error; preview assertion helpers cover cable rows.
- `cargo clippy --offline --locked --workspace --lib -- -D warnings`: passed.
- `npm run build`, `npm run format:check`, `cargo fmt --all -- --check` and
  `git diff --check`: passed.
- `node --test apps/desktop/tests/wire-route-guidance.test.mjs apps/desktop/tests/electrical-context-menu.test.mjs`:
  20 passed.
- `xtask ui-workflow 'Cable connector symbols'`: passed, including actual span and
  bend drags, exact coordinates, collapse, Escape cancellation and exact history.
  Neighbor browser workflows passed for wire segment/vertex dragging, wire section
  collapse and connected group movement. `xtask ui-smoke`: all 3 passed.

The broad `cargo check --offline --locked --workspace --tests --examples` was
interrupted to release the build lock for focused validation while the IDE's
independent check continued. No full all-target or native acceptance is claimed;
`xtask full`, the complete `xtask ui`, and `xtask desktop` remain release gates.
Logs: `target/cable-path-regressions.log`, `target/cable-path-domain-tests.log`,
`target/cable-bridge-path-tests2.log`, `target/cable-path-connectors-final.log`,
`target/cable-path-neighbour-rust2.log`, `target/cable-path-routes-final.log`,
`target/cable-path-clippy2.log`, `target/cable-path-browser-final.log`,
`target/cable-path-wire-browser.log`, `target/cable-path-smoke.log`,
`target/cable-path-ui-unit-final.log`, `target/cable-path-format-final.log` and
`target/cable-path-build-verified.log`. Intermediate failing runs remain in their
original logs; the final cable browser run uses the shared wire simplification
contract, which removes redundant requested corner points.


### Cable drawing edit parity — 2026-11-30

Cable paths now expose the normal inspector colour, stroke width, line pattern,
named-style and exact-vertex controls. Overrides/reset follow the same
object/view/style/project rules as wire routes; physical cable/core colour fields
stay separate. Each view owns its depiction's appearance, and new depictions copy
the route creation preset. Reusing attachments retains that appearance. The typed
`CablePath { view, cable }` property owner keeps scoped drawing edits separate from
physical cable selection. Raw vertex property history preserves derived versus
explicit path authorship exactly, even for equal-valued assignments.

Alt-click cable spans join the existing nudge selection. Cable-only and mixed
wire/cable groups share one checked X/Y offset, original indices, pointer snapping,
exact numeric offsets and one closed command batch. Captured context/sequence
comparison includes `cable_segments` beside `route_segments`; the combined owner
set must match selection. Superseded/invalid/stale proposals reject, endpoints stay
fixed and core maps remain unchanged. No-op offsets preserve geometry authorship
and redo. Whole-object deletion/layout is disabled for span groups. Closed path
commit validation now lives in `path_dispatch`; no action ID was added. The action
inventory regression's stale expected count was corrected to the existing 172.
Project schema 39 stores sparse cable appearance and rejects downgraded payloads.
See decision 0170.

Verification on macOS/aarch64, using `CARGO_BUILD_JOBS=2` and the desktop Cargo
cache (`CARGO_TARGET_DIR=apps/desktop/src-tauri/target`):

- `cargo test --offline --locked -p ecad-adapters --test connectors`: 18 passed,
  including scoped appearance, schema 39 round-trip/downgrade rejection, reset,
  equal-value vertex authorship, exact undo and no-op cable nudging.
- `cargo test --offline --locked -p ecad-adapters --test property_workflow --test connectors --test route_segment_groups`:
  property workflow 12, then-current connectors 17 and wire span groups 7 passed.
- `cargo test --offline --locked -p ecad-bridge --test cable_drawing --test wire_authoring`:
  8 cable and 26 wire tests passed on the integrated path-dispatch changes.
- `cargo test --offline --locked -p ecad-app --test action_contract`: 13 passed.
- `cargo clippy --offline --locked --workspace --lib -- -D warnings`: passed.
- `node --test apps/desktop/tests/wire-route-guidance.test.mjs apps/desktop/tests/electrical-context-menu.test.mjs apps/desktop/tests/workspace-navigation.test.mjs`:
  26 passed. `npm run format:check`, `cargo fmt --all -- --check` and
  `git diff --check`: passed. The UI smoke task's TypeScript/Vite build passed.
- `xtask ui-workflow 'Cable connector symbols'`: passed, including cable colour,
  width, pattern, Alt-click span groups, pointer drag, exact offsets and undo.
- `xtask ui-workflow 'Alt-click wire segments' 'Wire segment and vertex dragging' 'line styles on sheet routes'`:
  all 3 passed. `xtask ui-smoke`: all 3 passed. Browser suites ran sequentially.

Logs: `target/cable-parity-authorship.log`, `target/cable-parity-properties-final.log`,
`target/cable-parity-bridge-final.log`, `target/cable-parity-actions2.log`,
`target/cable-parity-clippy-final.log`, `target/cable-parity-unit.log`,
`target/cable-parity-format-final.log`, `target/cable-parity-browser4.log`,
`target/cable-parity-neighbour-ui.log` and `target/cable-parity-smoke.log`.
Intermediate logs retain the missing schema-39 reader allowlist, stale action-count
assertion and browser fixture failures corrected during iteration. The browser
fixture now waits for undo to finish rendering and re-exposes the original spans
before selecting them again. Full/all-target and native release gates were not
rerun; the focused checks do not establish cross-platform native acceptance.

### Cable span-selection visibility — 2026-11-30

Fixed disappearing cable strokes during span selection. The shared selected-span
CSS restores the parent's drawing colour through `--route-section-ink`; cable
rows now supply that variable alongside wire routes. The entire authored cable
remains visible beneath the selected-span overlay, with no document/topology edit.
The browser regression checks the actual computed cable stroke and complete point
list after each selected span, waiting for the existing colour transition. The
fixture also waits for cancellation availability and avoids sending an unnecessary
Escape after undo has already cleared spans, which could race with reselection.

Verification on macOS/aarch64, using the desktop Cargo cache:

- `xtask ui-workflow 'Cable connector symbols' 'Alt-click wire segments'`: both
  passed, including rendered cable visibility and neighboring wire span nudging.
- `xtask ui-smoke`: TypeScript/Vite build and all 3 workflows passed.
- `npm run format:check` and `git diff --check`: passed.

Logs: `target/cable-span-visibility-browser-pass.log`,
`target/cable-span-visibility-smoke.log` and
`target/cable-span-visibility-format-verified.log`. Earlier attempts retain the
transition/timing fixture failures. Rust code and persistence were unchanged;
full/native release gates were not rerun for this rendering fix.


### Live object label placement — 2026-11-30

Symbol designations, terminal captions and cable names can be selected and moved
independently through the normal layout tools. Caption text remains linked to the
owner, exact offsets survive history/save/reload, and owner movement carries its
captions without double movement when both are selected. Coupled previews include
caption positions. Labels are derived drawing targets, never extra physical objects
or disconnected literal annotations. Owned-pin labels remain independently editable
while their real pin geometry stays protected. Whole-symbol removal/undo retains
custom pin caption offsets. Project schema 40 stores sparse offsets on the existing
representation records and rejects downgraded records carrying those fields.
See decision 0171.

Verification on macOS/aarch64, using the desktop Cargo cache:

- `cargo test --offline --locked -p ecad-adapters --test object_label_workflow --test symbols`:
  3 caption regressions and 21 symbol tests passed, including exact owned-pin
  caption restoration after removing and undoing a symbol.
- Adapter suites `placement_workflow` (11), `transform_workflow` (13),
  `layout_workflow` (15), `property_workflow` (12) and `route_workflow` (17) passed.
- `cargo test --offline --locked -p ecad-bridge --test arrangement_bridge --test cable_drawing --test move_bridge`:
  4, 8 and 6 tests passed respectively.
- `cargo clippy --offline --locked --workspace --lib -- -D warnings`: passed.
- `node --test apps/desktop/tests/object-label-identities.test.mjs apps/desktop/tests/workspace-navigation.test.mjs apps/desktop/tests/electrical-context-menu.test.mjs`:
  all 15 passed.
- `xtask ui-workflow 'place device and repeat representation' 'Object labels select'`:
  both passed. The new workflow covers glyph dragging, retained selection,
  cancellation, unchanged electrical owners, undo/redo and save/reload. The group
  workflow includes enclosed pin captions and checks they translate exactly once.
- The neighboring `Cable connector symbols` browser workflow passed.
- `xtask ui-smoke`: TypeScript/Vite build and all 3 browser workflows passed.
- `npm run format:check`, `cargo fmt --all -- --check` and `git diff --check` passed.

Logs: `target/object-label-undo-final.log`, `target/object-label-tests2.log`,
`target/object-label-core-final-neighbours.log`, `target/object-label-bridge-tests2.log`,
`target/object-label-final-clippy.log`, `target/object-label-ui-unit.log`,
`target/object-label-selection-verified.log`, `target/object-label-ui-final.log`
`target/object-label-format-verified.log` and `target/object-label-smoke.log`.
Earlier browser logs retain a
fixture action-availability race and stale enclosure expectations; the final
group check exposed and fixed label selection reconciliation after a refresh.
An all-target check was interrupted during slow compilation to release its Cargo
lock for the focused checks. Full/native release gates were not rerun; these
checks do not establish cross-platform native acceptance.

### Single-contact cable overviews — 2026-12-01

- [x] Draw a cable on the pins of ordinary single-contact symbols, including
  the generic one-pin library connector. Start with zero assumed cores.
- [x] Assign an overview symbol to a detailed connector across sheets. Surface
  unassigned ends and wiring disagreements in Project diagnostics.
- [x] Convert a wire between single-contact symbols to an overview cable and
  convert an eligible cable back through its canvas menu. Retain exact undo.
- [x] Persist assignments, authored geometry and live labels in project schema 41.

See [drawing workflows](drawing-workflows.md#draw-a-cable-between-ordinary-single-contact-symbols)
and [decision 0172](decisions/0172-single-contact-cable-overviews.md).

Verification on macOS included the XLR assignment and conversion browser workflow,
the existing contextual cable and pin-wire workflows, all three UI smoke workflows,
the desktop TypeScript/Vite build, Prettier and workspace library Clippy.

A sheet marquee containing a cable and both endpoint symbols supports group drag, including when the cable is grabbed. Pins, captions and internal paths follow their owners in the same undoable move.

- [x] Copy and paste whole sheet selections with fresh electrical and drawing
  identities, collision-free designation and wire numbering, independent
  internal connections, cross-sheet placement and one undo step per paste.
  See [copy and paste sheet objects](drawing-workflows.md#copy-and-paste-sheet-objects).

## Desktop option-list review

| Surface | Implemented | Follow-up |
| --- | --- | --- |
| Cable library | New and Reload share the toolbar with Create cable from type. Duplicate, New revision and the applicable Remove or Restore command sit with the selected revision and in its pointer/keyboard menu. The footer holds Save and Revert. Native smoke verifies that New, Create and Save are reachable at comfortable density on macOS arm64. | — |
| Reports | Reports and traces remain directly accessible. Export CSV groups the export commands. Wire list groups Standard, With wire numbers and With physical fields. Each dispatches the existing export action. | Exercise native file choosers on each supported platform. |
| Templates | Saved choices and revision reviews use template names, sources and paper sizes. Identical captions have local ordinals. Sheet and default pickers group exact variants by definition, using authored variant names for family headings. New library publications display their recorded revision number. Legacy and project-only copies retain their exact references in expanded details. See [ADR 0174](decisions/0174-template-publication-labels.md). | — |
| Cable part mapping | Part cores and real conductors use the shared two-column mapper with explicit links, spare indicators and a mapped count. Requirements and declarations expand independently. Compatibility findings and acknowledgement remain in the review. Browser coverage verifies 24 reverse-order keyboard connections, focus retention, exact wiring and saved mappings after reopening. | — |
| Hierarchy | Device, terminal and interface context commands open the corresponding operation with the captured object selected. Duplicate names show their containing subsystem path in the operation and layout pickers. Same-path duplicates retain local ordinals. | — |
| Symbol placement | After library selection, placement shows the chosen name, available revision number and preview. Change symbol searches all available catalogue revisions in the placement window. Cancellation preserves designation, origin and bindings. The macOS native handoff, cancellation and selection also passed. | — |


Verification for this pass included 29 distinct Rust-backed browser workflows across the six surfaces and their neighbouring editing workflows, plus all three `cargo xtask ui-smoke` scenarios. The 17 tests in `cable-library.test.mjs`, `electrical-context-menu.test.mjs` and `workspace-navigation.test.mjs` passed. The desktop web build, Rust formatting check, Tauri debug build and native cable-library smoke (`npm run test:native-library -- --cables`) passed on macOS arm64.

Follow-up verification covered the saved-template chooser and defaults, template revision reviews, sheet creation, hierarchy layout and authoring, custom and variable-pin symbol placement, connector styles, and cable-library resizing. The macOS arm64 native fixtures exercised the detached symbol-to-placement handoff and comfortable-density cable controls. The CSV bridge tests exercised successful writes, cancellation, failed writes and stale targets. Interactive OS save panels on macOS, Windows and Linux remain a separate platform check.

Rust coverage used the `template_library`, `saved_template_choices`, `template_editor`, `project_template_bundles` and `wire_export` integration targets. The workspace-wide `cargo xtask full` stopped at Clippy's `result_large_err` lint in the `route_segment_groups`, `batch_wire_numbering` and `template_editor` test helpers.

### Sheet context menu

Right-click blank paper to open drawing actions. Paste uses the schematic object clipboard, and selection commands remain visible when disabled. Right-click a sheet in the Pages tree for whole-sheet operations. Shift+F10 opens the corresponding menu from either surface.

**Copy sheet** captures the sheet in the current project session. **Paste sheet** inserts it immediately after a clicked sheet, at the end of a clicked document, or at the end of the first document when invoked on the project root. Each paste activates a new sheet with a fresh identity and drawing number. **Duplicate sheet** inserts a copy beside the source in one step. It preserves the source template, entries, view placement, sheet-owned connection labels and hierarchy layout. Both sheets reference the same source view. Each paste or duplication creates one undo step.

### Pages tree folders

Right-click the project, a drawing document or a folder and choose **New folder…**. The project root targets the first drawing document. Drag a sheet onto a folder, or choose **Move to folder…** on the sheet. The chooser accepts existing folders and new paths such as `Controls/Power`. Clearing the path returns a sheet to its document root. Folders accept **Paste sheet**. **Remove empty folder** is available on empty branches.

Folder edits participate in project undo/redo. Project format v43 stores folder paths and explicitly created empty folders. Drawing-document membership, page order and the printed drawing list are independent of these tree groups.

In the Pages tree, right-clicking the blank space opens the project menu for folder creation, sheet creation and paste. Dropping a filed sheet onto that space or the project heading moves it to the top level of its owning document in one undo step.

### Automatic dialog previews

Sheets and paper, company/contact profile imports, hierarchy edits, connection labels and wire endpoint changes refresh their previews when the draft changes. Apply uses the latest validated proposal. Cancelling a dialog discards its preview.
