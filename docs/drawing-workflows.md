# Drawing and editing workflows

Line, Rectangle, Circle, Ellipse and Polygon stay active after placement in the sheet, symbol and template editors. Escape exits and discards any unfinished shape. Each completed shape is one undo step. Click the first point to reveal compact dimension fields, or drag to place directly. Polygons also offer a side count before the first point. **Edit → Repeat last shape** (Shift+R on the canvas) restarts the most recently completed two-point shape tool in that editor. Cancelling a different shape or undoing a placement retains the last completed tool for the current session.

In the symbol editor, **Locate off-grid pin** selects a pin that misses the schematic wiring grid. With several such pins, repeated clicks cycle through them in tree order. The canvas pans only if the target is outside the visible drawing area and preserves the current zoom.

While routing on a sheet, the target halo has a caption at the connection point. It names the source or destination terminal, identifies a floating-end join or T junction, and gives a short reason or next step for a blocked join. Click a valid T-junction target to create and connect it in one undoable edit. A blocked section says whether it is a wire or cable and suggests a free end, device pin or junction. Direct terminal boundary warnings name the terminal and the subsystem interface it needs.

In sheet selection mode, hovering over a wire stroke highlights the whole route and shows **Select whole wire**. With that route selected, moving over another span highlights the span and shows its segment number before the next click. Hover a free end to see where dragging resumes routing, a bend grip to identify the bend a drag will move, or a junction dot to see its designation and current count of connected wire ends. Select the dot to keep its designation and count in the status bar and highlight its directly connected wire paths on the active sheet. The count includes undrawn conductors and updates when branches change. Selecting a span shows dashed rings at the ends a cut would expose on this sheet. The selection status distinguishes two free ends, one free end and removal of the last drawn span. For a span touching an attached end, it also names the terminal the wire would detach from. At a junction or splice terminal it shows how many wire ends will remain attached, including wiring on other sheets and undrawn conductors. For a cable core, the preview names the cable that retains the core. A middle cut makes the B-side a standalone wire, and cutting the only span leaves an unplaced spare. If the same conductor is drawn in other views, the preview names each view where the cut removes its entire wire path. The preview identifies any wire number or core mark retained or removed by the cut. On a split, labels beside the two rings identify the A-side and B-side in route order. Only the A-side keeps those markings. Hover the selection status to read the full preview in a narrow window.

For overlapping wire strokes, right-click the shared span and choose **Select other…**. The picker shows each wire’s number, cable or core mark when present, and terminal designations or free ends. Hover or focus an entry to highlight its route. Choose the wire, then click the shared span again to select its segment before cutting.

The [shared contextual editor contract](contextual-editor-integration.md) governs selection, inspection, field/tool reuse and stable shell layout. This document includes both working behavior and target requirements; the [capability checklist](implementation-checklist.md) and [roadmap](roadmap.md) own current status/order.

Working foundations include whole conductor routes, exact movement/transforms, deterministic snapping/previews, shared text/path/primitive tools, symbol authoring/placement, connector feedback, direct orthogonal route segment edits and reusable grid contexts. Visual-bounds layout, persistent constraints, richer crossings/hops and broader topology editing remain extensions. Geometry never establishes connectivity. See [ADRs 0012](decisions/0012-whole-conductor-routes.md) and [0074](decisions/0074-direct-wire-segment-editing.md).

## Current drawing tools and gestures

Desktop interaction reference, 26 November 2026. Start in **Drawing** on a sheet, **Symbol** when editing a definition, or **Template** when editing a page layout. If a ribbon tool is hidden, check the group menu, **More…**, or **Search commands**. Selecting existing artwork exposes a different set of tools in **Properties**.

### Creating and editing artwork

| Feature | Where it is exposed | How to use it |
| --- | --- | --- |
| Line | All three editors | Place the start and end. Select the stroke and drag an endpoint to reshape it, or drag the stroke to move it. Properties offers endpoint coordinates, length and angle. Changing length or angle holds the start fixed. |
| Rectangle | All three | Place opposite corners. Select the outline for four edge and four corner grips. An edge changes one dimension. A corner changes both. In Properties, enter X, Y, width or height. Choose **Draw → Corners → Fillet** to open the corner controls. In **Fillet corners**, toggle the corners by position and enter a shared **Corner radius**. For example, select both left buttons and enter 2 mm to round just the left end. **Draw → Corners → Chamfer** opens the setback field. A positive setback bevels all four corners and produces an editable closed path. |
| Ellipse and circle | All three editors | Define an ellipse by its bounding corners or use **Circle** to place a centre and rim. A selected ellipse has four axis grips. The inspector offers a centre-preserving radius edit when the circle’s radius is a whole micrometre. |
| Path and vertices | **Path** in all three | Click successive vertices. With the canvas focused, Backspace takes back the last point, Enter finishes and Escape cancels. Drag a selected vertex or edit its X/Y in Properties. The vertex table can insert, remove, reverse and close the path. For a line or rectangle, choose **Edit vertices** to switch from dimensions to individual coordinates. Focusing a vertex highlights its grip. |
| Modify straight lines | Sheet **Draw → Modify** | **Trim** removes the side you pick up to a crossing boundary. **Extend** meets a boundary beyond an endpoint. Pick the line first and the boundary second. For **Fillet** or **Chamfer**, pick the side of each line to keep and enter a radius or equal setback. **Offset** takes a distance and a click on the side for the parallel copy. A completed fillet exposes start, radius and end grips. Drag the radius grip to reshape the curve with the endpoints fixed. For an older sampled fillet, select the path and choose **Properties → Geometry → Convert to circular arc**. The canvas previews the result. Press Enter or Apply to commit one undo step and continue. Escape discards the preview and leaves the tool. |
| Regular polygon | Drawing, Symbol and Template | Place the centre, then point to the first vertex or type a radius. Tab moves to the angle, then the 3–32 side selector. Change the sides while previewing and press Enter in a dimension field or click to place. The result is a closed path. Its vertices remain individually editable. The side count is a creation setting. |
| Text | All three | Place a sheet annotation, symbol text anchored to the definition, or template text containing literal text and field variables. Double-click a placed **sheet annotation** to type directly. Enter inserts a newline, Ctrl/Cmd+Enter accepts and Escape cancels. Use the contextual inspector for formatting. |
| Pictures | Drawing and Template | Use **Insert → Picture** for a sheet reference or template artwork. Template cells can also contain a picture. |
| Arrange and repeat | Drawing and Symbol, with a smaller Move toolset in Template | Drag artwork to move it. On a sheet, right-click a draggable selection for **Move precisely…**. Sheet **Arrange** and symbol **Arrange** offer move, quarter-turn rotation, mirror, alignment and distribution. Alignment and distribution use object origins. Symbol also offers **Duplicate**. For repeated sheet annotation or symbol placement, choose **Place another**. |

### Selection, navigation and precision

| Intention | Current interaction |
| --- | --- |
| Select several objects | On a sheet or symbol, drag from empty canvas left to right to enclose complete objects, or right to left to include anything touched. Shift adds to a marquee selection. Shift-click toggles an object. In a template, select artwork on paper or in the tree. Drag across table cells for a cell range. |
| Navigate | Wheel zooms about the pointer. Middle-drag pans. Shift-scroll pans horizontally and Ctrl-scroll vertically. **Fit** brings the drawing back into view. |
| Draw to an exact size | For a rectangle in any editor, click the first corner, type a width, press **Tab**, type a height and press **Enter**. Negative values extend left or up. Leave either field empty to size that axis with the pointer and click to place. The padlock captures the live dimension or releases a fixed value. For a line, type a length, press **Tab** for the angle and press **Enter** to place. Positive angles turn anticlockwise from the right. Lock just the length to aim freely, or lock just the angle to set the length with the pointer. For a circle, click the centre and move to the rim. Type a radius or edit **Diameter** to set the same size. Clear the fixed field to resume pointer sizing. Press **Enter** to place. On sheets and symbols, **Tab** or **Dimensions** opens exact entry for ellipses. Templates also expose artwork dimensions in Properties after placement. |
| Aim at existing geometry | Sheet and symbol artwork tools offer object snaps appropriate to the gesture, including endpoints, midpoints, centres, quadrants and intersections. Read the target at the cursor. The Sheet and Symbol editors mark the acquired point with a shape for the snap type. A square marks an endpoint, a triangle marks a midpoint and an X marks an intersection. Object snaps also highlight their source geometry. When drawing or moving artwork on a sheet or in the Symbol editor, an acquired point stays held a little beyond capture range while no other snap candidate is in reach. Where several candidates are offered, use **[** or **]** to cycle. Hold **Alt** to suppress snapping. Template artwork uses its grid and exact property fields. |
| Constrain a graphical line | A thin dashed guide appears when the live line preview is within 4 screen pixels of horizontal or vertical. It shows the axis while leaving the endpoint free. After the first point on a sheet or symbol, use **Ortho** for horizontal or vertical, or **Polar** for 15°, 30° or 45° increments. The line endpoint selector also offers **Perpendicular**, **Tangent** and **Nearest point**. |
| Recover from an edit | Escape cancels an in-progress gesture. Undo reverses a completed edit. When a text or numeric field has focus, typing and editing keys belong to that field. |

### Electrical and page-layout interactions

| Feature | Current interaction |
| --- | --- |
| Wire routing | Choose **Drawing → Wire**. Start in empty space or at a pin, then click bends. Enter or double-click finishes a floating end. Drag an existing free-end grip, release to accept the first bend, then continue by clicking. |
| Connect or branch | While routing, click a highlighted real pin (green), compatible free end (cyan) or eligible wire section (violet). Two compatible ends become one continuous wire. A T connection creates or reuses a junction dot. Simply crossing another wire leaves connectivity unchanged. |
| Edit or cut a wire | Click once for the route, then click a section for that span. Drag an orthogonal segment to shift it while keeping its neighbours connected. Delete/Backspace cuts the selected span and leaves the surviving geometry in place. Escape returns from section to whole-route selection. **Edit wire path → Collapse section** simplifies the route while preserving its end connections. |
| Place symbols and design pins | **Drawing → Symbol** opens the library picker. Enter or double-click a revision to continue to placement. Within the Symbol editor, use **Add pin** or **Place pin**. Turn on **Schematic pin grid** to see the wiring reference and **Snap pins to schematic grid** to constrain pin placement independently of fine artwork. |
| Edit template tables | Select a cell or range on paper. Use **Tables → Split**, **Merge**, **Boundary** or **Layout** for structure. Use Properties for cell captions, contents and formatting. |

### First usability pass

Use three short tasks before expanding the ribbon. Record where someone pauses, opens the wrong surface, or has to undo. These are proposed observations and candidate changes.

| Task | What to watch | Change to try if needed |
| --- | --- | --- |
| Draw a 20 × 10 mm rectangle on a sheet, resize one edge, then repeat in a template | Can the designer find exact input after the first click? Can they predict whether a drag will move or resize? Does the transition to Properties in Template interrupt the task? | Check the shared width and height fields for discoverability and verify that locking just the width still allows pointer placement. |
| Move a wire, select and cut one span, undo, then branch into the wire | Before Delete, can the designer say what will disappear? Can they distinguish an endpoint join from a T branch before clicking? | Show a short target label at the pointer, such as **Wire section 2**, **Join ends** or **Create junction**, alongside the existing visual feedback. |
| Design a symbol with fine artwork and two pins, then place and wire it | Can the designer find the pin-grid controls and identify an off-grid terminal before leaving the editor? | Make the existing off-grid count lead directly to the affected pin if locating it is the sticking point. |

For prioritisation, give scope mistakes such as deleting the wrong geometry more weight than an extra click. Keep advanced CAD commands such as general trim/extend, fillet, offset and native arc creation on the drafting roadmap.

## Design intent

The implemented Wire tool now includes eligible real-pin targeting: a zoom-aware capture radius, deterministic same-view snap query, source-terminal exclusion and a pulsing green target halo (steady with reduced motion). A click explicitly accepts the real pin resolved at its own captured position; hover, route crossings and generic drawing snaps never create a connection by themselves. See [decision 0073](decisions/0073-sheet-deletion-and-terminal-connections.md).

Drawing → Wire also starts in empty space, without an endpoint dialog. Click bends, then Enter or double-click to finish floating; a real-pin click finishes an explicit connection. Hover a genuinely free wire end and drag its grip to continue. Release accepts the first new bend, then click routing continues without holding the button. Escape cancels the entire draft or extension; one finish is one exact undo step. Multi-view terminal attachment uses Review wire endpoints. See [decision 0151](decisions/0151-floating-wire-drafting-and-continuation.md).

Make precise drawings easy to create and easy to revise. Users should be able to predict an operation before committing it, select an object at the right level, and change its geometry without reconstructing it from unrelated segments.

Take inspiration from the explicit geometry and constraints of a sketch editor and the keyboard-driven placement and connectivity tools of schematic CAD. A complete mechanical sketch solver is not required to deliver predictable electrical drawing tools.

## Structured drawing objects

Distinguish the following concepts:

| Object | Editing behavior |
| --- | --- |
| Electrical connection | Retains its terminal references and electrical identity independently of the shape used to display it. |
| Route | An ordered path representing a connection in a particular view, with editable vertices, segments, and endpoint anchors. |
| Graphical polyline | An editable path with no implied electrical meaning. |
| Shape | A rectangle, circle, arc, or other supported primitive that retains its defining parameters. |
| Symbol instance | A positioned representation linked to a device, with explicit terminal and label anchors. |
| Group | A collection that can be transformed together without changing the electrical identity of its members. |
| Array | A repeat-placement definition with a source, count, spacing, and instance membership. |
| Image attachment | A document object referencing an asset, with placement, crop, and display properties. |

Internal use of segments is acceptable; users must not be forced to manage every segment separately. Branch points are explicit topology boundaries. Selecting a route, a connected branch, or a complete network must be distinguishable operations rather than an ambiguous definition of "whole wire".

Every text value supports multiple lines without changing object type. Desktop text editors use Enter for a newline and Ctrl/Cmd+Enter or Apply to commit. Blank lines and indentation render within the same annotation, with complete text-block selection/Fit bounds. See [unified multiline text](decisions/0022-unified-multiline-text.md).

Labels should support attachment to their owning symbol or route, with editable offsets. Deliberately moving a label must not silently detach it from its owner.

## Predictable interaction and selection

The project page explorer supports drag ordering within an owning document, with an above/below insertion marker and one revision-captured project undo step. Drawing numbers, geometry and the active editor stay unchanged. Cancellation, outside/cross-document drops and pending input do not commit an order change. This uses the existing registered sheet action and Move command; open-tab ordering remains a separate workspace preference. Sheets and paper retains Move up/Move down for keyboard access.

- Clearly identify the active tool, selection level, snap target, and operation being previewed.
- Select whole objects by default; enter vertex, segment, or group-member editing deliberately.
- Allow expansion from a segment to its route and, separately, to a connected branch or network.
- Provide selection filters, lock controls, and cycling through overlapping candidates.
- Implemented desktop: left-to-right window selection encloses complete painted geometry; right-to-left crossing selects touched objects. Shift adds results; Escape cancels. Empty primary drag selects; Shift-scroll pans horizontally, Ctrl-scroll vertically, and unmodified scroll zooms at the cursor. Middle-button drag also pans. Direct object dragging preserves the grabbed offset and selected group, then commits one closed Rust proposal on release. See [pointer controls](decisions/0019-cad-pointer-controls.md).
- Preserve the current selection for successive property, alignment, and transform operations where practical.
- Preview operations before committing. Escape cancels the active preview without leaving partial document changes; define consistent behavior for ending a tool and clearing selection.
- Make each completed operation a coherent undoable command. Copy, paste, duplicate, grouping, and transforms follow the same command rules.

Nested groups, routes, and device symbols require explicit hit-testing priorities. Reference images and locked background geometry should not intercept ordinary electrical selection unless intentionally targeted.

## Implemented orthogonal group transforms

Quarter-turns and reflections use explicit pivots in micrometres, never an implicit selection centre. Positive 90 maps relative `(x, y)` to `(-y, x)` in document coordinates; visual clockwise naming depends on the future viewport convention. Vertical-axis mirroring changes x about `pivot.x`; horizontal-axis mirroring changes y about `pivot.y`. Every selected graphical path vertex transforms. Routes transform completely when both anchors are selected, including self-loops at the pivot; other connections adjust their moved endpoint locally. Electrical bindings, ordered endpoints, view membership, and appearance stay intact. Annotations transform position while glyphs remain upright.

A fixed origin is not proof of a no-op: reports separate changed geometry from changed origins and include actual route changes. Exact closed previews support all layout actions, with R for rotation requests and a remappable unbound mirror action. Overflow and invalid local routes reject atomically; undo restores stored geometry rather than applying an inverse transform. Desktop R/mirror controls now expose exact numeric pivots and reviewed preview/commit/cancel in the reserved tool strip. Arbitrary angles/scaling, text orientation and pointer-picked pivots remain extensions. Symbol handling must honor its explicit owned-pin/route contract rather than inherit unsupported generic transforms. See [decision 0015](decisions/0015-orthogonal-group-transforms.md).

## Coordinates, snapping, and constraints

Implemented subset: one view supplies terminal anchors, whole-path endpoints, rounded segment midpoints, and the nearest representable grid point. Rank those source classes in that order, then squared distance and typed identity. Tolerance is an explicit inclusive circle in document micrometres. Grid half ties choose smaller coordinates; midpoints round down independently on each axis. Numeric movement bypasses snapping. Pointer movement supports explicit candidate cycling/suppression and excludes selected geometry plus routes touching selected anchors. Snap coincidence creates no electrical attachment. Immutable previews expose the exact proposed selected records and affected routes; commit uses their original session revision, including for no-ops. Dropping a preview cancels without document edits. See [decision 0014](decisions/0014-deterministic-snapping-and-previews.md). The desktop now converts screen tolerance and shows snap feedback for move/annotation placement. Native interaction validation, hysteresis and alignment snapping remain future work.

Store geometry in defined document units independently of screen pixels and zoom. Support numeric positions, offsets, rotation, and dimensions through tool input or properties.

Provide grid, endpoint, terminal, midpoint, and alignment snapping as appropriate to the active tool. Resolve candidates using documented priorities and deterministic tie-breaking. Highlight the winning target and allow cycling or temporary snap suppression. Snap tolerance should be understandable at different zoom levels, without moving the target as the pointer remains nearby.

Support explicit orthogonal drawing and, where useful, 45-degree and unrestricted modes. Users can switch bend orientation during route placement and see the resulting path before clicking. Numeric input must take precedence over an incompatible snap, or clearly explain the conflict.

Distinguish temporary placement aids from persistent constraints. Snapping to a drawing alignment must not silently create a permanent relationship. Electrical endpoint attachment is a separate, explicit relationship.

Candidate initial persistent relationships are locked positions, horizontal/vertical segments, endpoint attachment, and label or image anchoring. Alignment and distribution can initially be one-shot commands. More extensive equal-spacing, dimensional, or parametric constraints require a separate scope decision.

If constraints cannot all be satisfied, report the conflict and retain the last valid state. Do not silently shift unrelated objects or discard constraints. Given the same document, settings, and operation inputs, committed geometry should be reproducible.

## Alignment and distribution

Implemented headless subset: annotation positions, first vertices of graphical polylines, and placed-terminal positions act as explicit origins. Numeric alignment preserves the other axis. Distribution fixes the extreme origins, sorts coordinate ties by typed identity, and rounds fractional offsets down to micrometres; gaps differ by at most one micrometre. Complete selections are deduplicated and must belong to one view; unsupported targets are reported. Connected routes move through selected anchors. These operations create no persistent constraints and do not apply hidden grid rounding. See [decision 0013](decisions/0013-origin-layout-and-group-movement.md). The desktop now exposes these origin operations through Drawing, Edit and command search, with exact coordinate/axis controls, retained previews and one-step history. See [decision 0025](decisions/0025-desktop-origin-arrangement.md). The broader requirements below remain planned.

Support left/right/top/bottom alignment, horizontal/vertical centres, equal centre spacing, and equal edge gaps. Let users choose whether alignment uses object bounds, origins, or meaningful anchors such as terminal rows. State the basis visibly.

Choose an explicit reference: a key object, selection bounds, page, or numeric coordinate. Do not rely on an undocumented selection order. Distribution should distinguish equal gaps from equal pitch; offer a fixed pitch where useful. Locked objects and connected routes need a defined policy and visible applicability.

Alignment may create coordinates outside the placement grid. Define whether exact alignment or grid adherence wins; do not quietly round the result so the requested alignment is lost.

When electrical symbols move, the operation uses a visible connection-preservation policy. Alignment is a layout operation and should not accidentally reassign terminals or create new junctions.

## Repeat placement and arrays

Start with linear and rectangular arrays: count, direction, pitch, and preview. Retain the array definition so users can change spacing or count after placement, rather than editing every copy. Radial arrays and elaborate pattern constraints can follow later.

Distinguish independent duplication from a retained array. Array instances need stable identities; increasing count should not regenerate existing instances. Reducing count must report affected electrical connections and instance overrides before removal. Provide an explicit way to release instances into independent objects.

Copying a symbol can mean creating a new device or adding another representation of an existing device. Make that choice explicit. New devices need new identities and designation handling; ordinary duplication must not inherit the same device identity accidentally.

Do not duplicate electrical connections to external objects merely because the selected source is wired. Define separately whether duplication includes internal wiring within a selected assembly. Repeated functional assemblies should eventually use reusable subsystem definitions, rather than relying solely on graphical arrays.

## Route creation and later editing

Users can move a whole eligible route, drag a segment, reposition a bend, insert or remove a waypoint, and replace a selected portion of a route. Preserve the identity, conductor assignment, labels, and terminal attachments during geometry-only edits.

Connection-preserving movement adjusts the affected route locally. Keep unaffected bends stable and allow users to pin waypoints. Candidate routing rules should favor a small, reproducible change and must not globally optimize the sheet on every move. If an acceptable local adjustment cannot be produced, show the problem and allow manual correction or cancellation.

Moving connected devices defaults toward preserving their terminal connections. A distinct detach or reconnect operation makes electrical changes visible. A free move of graphical objects has no implied electrical effect. Resolve the exact shortcuts and naming during interaction design.

Merging collinear segments and removing redundant points must preserve branch points, pinned geometry, endpoint references, and label anchors. Cosmetic simplification must not change electrical topology. Multiple views of the same electrical object retain independent route geometry.

Wire selection now uses a plain first click for the whole route, then a further click on the sole selected route for one section. Further clicks change the section; Escape returns to the whole route. The section is highlighted independently, and Edit wire path opens on its captured index. Selecting a span previews the cut in the canvas and selection status. Delete or Backspace removes the span and retains the surviving pieces in place. New ends are free and unresolved. Shift-click retains whole-object selection. See [decision 0149](decisions/0149-captured-wire-section-selection.md).

Implemented desktop segment editing: grab an orthogonal route segment and drag perpendicular to it. Straight anchored routes acquire two elbows, and moving a terminal leg sideways adds a connector stub while preserving the attached endpoint. Release commits the final closed preview as one undo operation; Escape cancels. Select one orthogonal route to expose interior vertex handles; dragging one retains its previous/next vertices and inserts local elbows as needed. Attached endpoints have no movement handles; genuinely free endpoints have continuation grips. Edit → Edit wire path offers exact segment coordinates and vertex X/Y positions through the same command. Actual segment/waypoint edits remove redundant between-points on horizontal and vertical legs of the edited route; literal no-ops retain the original path exactly. Reversals are retained. Waypoint insertion/removal UI and obstacle routing remain later work. Interior handle behavior is recorded in [decision 0092](decisions/0092-interior-route-vertex-handles.md). See [decision 0074](decisions/0074-direct-wire-segment-editing.md).

Edit → Review wire endpoints is the explicit electrical operation: choose A/B and a real terminal, or disconnect it. Every existing route across all views requires an existing same-view target anchor, a retained free end when disconnecting, or explicit removal. No target is inferred from geometry, and missing placements are not created. A closed whole-project preview commits as one exact undo step; cancellation and rejected ownership/cable/hierarchy checks preserve history. See [decision 0093](decisions/0093-reviewed-conductor-termination-changes.md).

## Crossings, junctions, and wire hops

The [topology contract](electrical-topology.md) defines real junction/splice terminals, conductive terminal bridges and screen bonds separately from drawing hops. Fixed internal links and continuity observations are implemented headlessly. Junction/splice creation now reviews explicit free ends and requires approval to remove all affected routes, including hidden views; it does not create a drawing dot, symbol or anchor. Terminal bridges, screen bonds and richer junction placement remain extensions.

A geometric crossing alone does not establish electrical connectivity. Creating a junction is an intentional electrical action with visible feedback. Endpoint placement on an existing route may offer connection creation, but the preview must make the resulting junction explicit.

Support project conventions for plain crossings, bridge/hop arcs, and gaps. A hop is a derived drawing treatment of a non-connected crossing, not an unrelated arc that users have to maintain manually. It must not change physical cable length or electrical properties.

Define a deterministic rule for which route receives the hop, with an explicit override where needed. Size and appearance inherit project styles. Recompute crossings after route edits and use the same result in print/export. Connected junctions must never be presented as non-connected hops.

Crowded crossings, overlapping collinear routes, and crossings too close to terminals need defined diagnostics or fallback presentation. Do not use a hop to hide ambiguous geometry.

## Images and reference drawings

Users can insert images through file selection, paste, or drag-and-drop. Choose supported formats during requirements work. An attached reference image has no electrical connectivity.

Copy the original image asset into the project and keep its placement as a separate text-based object. The initial PNG slice embeds a deduplicated asset table in atomic JSON saves; binary sidecars remain a future packaging change ([decision 0058](decisions/0058-portable-pictures.md)). Reference one asset from several placements without duplicating its bytes. With future sidecar packaging, Git can track the image as a binary asset while reviewing position, crop, and other placement changes as text.

Support aspect-preserving resizing, numeric dimensions and rotation, non-destructive cropping, opacity, stacking order, locking, and visibility. Distinguish crop from resize in the handles and properties. Replacing an image should retain its placement and explicitly define whether its size or aspect ratio is preserved.

Allow page-relative placement and optional anchoring to a symbol or group with an editable offset. An anchored image follows its owner. Define what happens when its owner is deleted rather than leaving an unexplained dangling reference.

Reference backgrounds can be locked and excluded from normal selection. If tracing to a known scale is in the first target workflow, provide calibration against a known distance. An image background still does not supply electrical snap points automatically.

Make print/export inclusion explicit so a tracing background can remain visible in the editor without appearing in final drawings. External image links, if supported, must be explicit and report missing assets; do not create hidden absolute-path dependencies on one user's workstation.

## Proposed delivery slices

1. **Editing foundations:** Whole-object and sub-element selection, grid and terminal snapping, numerical placement, structured paths, local route editing, basic shapes, grouping, alignment/distribution, connection previews, and undo/redo.
2. **Practical drawing tools:** Portable image insertion and transforms, repeat placement, retained linear/rectangular arrays, and derived crossing treatments. Keep their data-model needs in view from the start.
3. **Further parametric tools:** Rich persistent geometric constraints, radial patterns, advanced obstacle-aware routing, and reference-drawing calibration if not required earlier.

These are sequencing proposals, not a commitment to include every tool in the first end-to-end electrical milestone.

## Acceptance scenarios

- Draw a five-segment connection, move its middle segment, add a waypoint, and reopen the project. It remains one editable route with the same terminal references and conductor assignment.
- Move a wired device while preserving connections. Unaffected bends remain stable, terminal attachments remain correct, and one undo restores the operation.
- Align six devices to a chosen terminal reference and distribute them at a numeric pitch. Repeat after changing zoom; document coordinates are unchanged.
- Create a rectangular device array, change pitch and count, and verify retained instance identities and explicit handling of any removed connected instances.
- Cross two unrelated routes. Show a hop, move the crossing, and verify the hop follows it without creating a junction. Then intentionally create a junction and verify the hop disappears.
- Insert and crop an image, lock it as a reference, anchor another placement to a group, and move the group. Reopen on another workstation without the original source path and verify the assets and transforms remain available.
- Cancel an in-progress draw or array operation; no partial objects or accidental connections remain. Undo and redo each completed edit as a whole operation.
- Review a route or image-transform change in Git. Geometry edits do not rewrite unrelated electrical definitions or duplicate unchanged image assets.

## Architecture questions to resolve

- How are branch topology and per-view route geometry related without confusing route selection with electrical network selection?
- Which coordinates, tolerances, and serialization rules preserve precision and stable diffs?
- Which lightweight constraint and local routing rules deliver the initial editing experience?
- How do anchoring, array membership, grouping, and styles compose without circular dependencies?
- Which geometry and hit-testing services are shared between interactive rendering and export?
- How does a preview remain responsive while the committed operation passes through the authoritative command and validation model?

The current shared PNG/JPEG/static SVG slice supports browsing, exact placement properties, fit/fill/stretch, replacement/removal and translation in schematics and templates, plus cell-bound pictures. The broader image workflow above remains target scope; paste/drop, rotation, explicit crop handles, anchoring/locking and output parity are not yet implemented.

JPEG and SVG keep their original copied bytes; SVG stays vector. Import rejects external dependencies and unsupported active/embedded content. See [decision 0059](decisions/0059-image-formats-and-exclusive-cells.md).


Shared visual primitives: schematic Line and Rectangle actions now use the same click–click/drag gesture as template primitives and the same headless checked vertex construction. A schematic rectangle is one closed graphical polyline; it does not create connectivity. Endpoint previews retain source-view snapping and original revision/token guards. Template adapters retain paper bounds/native shape carriers. New editor kinds should supply adapters to these shared tools. See [decision 0062](decisions/0062-shared-text-and-primitive-tools.md).


## First visible device placement

The Drawing ribbon and command search expose Place generic device and Place existing device representation. The initial placement dialog uses exact view coordinates through shared unit controls. Generic placement commits the saved two-pin body, one real device with two terminals and its mapped representation/anchors as one operation; another representation retains the existing equipment identity. The body and live designation are selectable independently of other representations. Pin circles address real owned terminal anchors. Shared inspector text controls update representation appearance; designation edits update the real device and every projected label. Move and body dragging use the existing closed previews, snap exclusions and exact connected-route layout/undo. Symbols support translation and mirroring about an explicit horizontal or vertical pivot axis. Mirror transforms complete owned pins and their connected routes while retaining electrical identity and readable text. Rotation and independent owned-pin movement remain unavailable. Queued pointer placement and custom symbol editing retain their own task gates. See [decision 0071](decisions/0071-visible-device-representations.md).

The drawing-sheet visual grid and pointer snap grid now share one exact workspace spacing at drawing origin (0, 0). The footer toggles visibility; its settings separate visibility from grid snapping and offer dots/lines. Dense visual grids thin with zoom while snap spacing stays fixed. Other snap sources retain their existing priority, and grid coincidence never attaches electrical ends. See [decision 0075](decisions/0075-visible-drawing-grid.md).

Definition-local symbol connectors now support circle, square, triangle and pill markers, with facing and lead presentation independent of electrical identity. Identifier text has an exact relative offset, editable numerically or by grid-snapped dragging. Marker/label rendering is shared across the symbol editor, saved-body previews and drawing sheets; project identifiers still resolve real terminal numbers. Existing occurrences stay pinned until reviewed adoption. See [0085](decisions/0085-symbol-connector-graphics-and-identifier-placement.md) and the implementation checklist for verified scope.

Hierarchy sheets now place project-owned semantic device/subsystem glyphs and existing cable overviews independently of electrical ownership. Their focus restricts hierarchy placements to immediate occurrences, not the ownership of ordinary source-view drawing objects. Cable endpoints derive from actual ordered cable overview ends; interior bends and node origins are separate exact layout intent. Interface continuations navigate between explicit representations exposing the same actual terminal and never establish connectivity. Existing real-terminal anchors and detailed conductor routes remain the wire editing surface. Numeric layout, stable destinations and transient return navigation are implemented; generic move/style integration and pointer/bend handles for hierarchy glyphs remain extensions. See [ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md).

### Explicit repeated sheet placement

Schematic annotation/symbol placement and new connection labels offer **Place
another** alongside their one-shot completion. It commits the current preview and
prepares a fresh identity at the new revision. Retain applicable content/body,
appearance and explicit bindings; each placement is one undo step. New devices get
fresh terminals and a suggested unused designation. Existing-device symbols and
labels retain their deliberately chosen equipment. Connection labels require a
new Preview for each new label. Escape cancels only the uncommitted next preview.
This is not a persistent array or an automatic repeat mode. See
[ADR 0144](decisions/0144-explicit-repeated-sheet-placement.md).

### Connected section removal

Edit wire path exposes Collapse section for the chosen original segment. It validates and directly reconnects the outer neighbors with a direct leg or shorter valid orthogonal elbow replacement, retaining both endpoint positions as one exact undo step. Required sections reject with an explanation. A dashed accent overlay marks the original section. Fields retain local Delete/Backspace. Canvas Delete/Backspace do not collapse a section. Direct diagonal manipulation remains follow-up work; electrical section deletion is described below. See ADR 0148.

### Electrical section cuts

With a section selected, Delete/Backspace or Delete selection deletes that span directly as one exact undo transaction. No confirmation or acknowledgement checkbox is shown. An interior cut creates separately identified A/B wire pieces; an end cut trims and frees the relevant end. The original A-side keeps its wire number and any cable/core membership. A new B-side wire copies insulation/area but has no duplicated number, core marking or cable assignment. Numbering, cable and obsolete other-view representation changes are reported after success. Undo restores all affected views and physical data. Pinned internals remain protected. A sole allocated cable-core path becomes an unplaced spare; a sole standalone wire is removed. New ends remain unresolved until explicit no-connect directives exist. Failed cuts expose an error/retry/cancel panel. See decisions 0150 and [0153](decisions/0153-direct-undoable-edits-and-explicit-precision.md).

## Wire joins while routing

Wire targeting distinguishes green real pins, cyan floating ends and violet interior sections. Available targets pulse; reduced-motion preferences keep them steady. Red targets explain why a join is unavailable. Click an end/section to connect directly after validation; Undo reverses the complete connection. Hover alone never connects. Escape cancels an unfinished route. Two ends become one continuous wire. A T branch creates a real junction dot and independently identified target pieces; an existing junction is reused. Crossings alone never connect.

Compatible cable-core end merges preserve the allocated core and mapping. Arbitrary allocated-core mid-span taps, two-core merges, incompatible physical values/numbering, pinned changes and unresolved other views require separate explicit resolution. See [ADR 0152](decisions/0152-explicit-wire-joins-and-junction-targets.md).


## Direct manipulation and precise movement

Dragging an object or wire segment shows the geometry preview and snap feedback without opening numeric controls. Release completes one undoable edit; Escape cancels. Right-click a draggable object or selected group and choose **Move precisely…** to open reference and absolute-coordinate controls explicitly. The same precise tool remains available with M and existing Move commands. Invalid drag destinations cancel rather than leaving a hidden active tool. See [ADR 0153](decisions/0153-direct-undoable-edits-and-explicit-precision.md) for the confirmation audit and remaining automatic-preview candidates.


Electrical authoring and subsystem/template revision forms compare automatically without a Preview button. One Apply drains the latest input proposal and commits only if valid; errors retain exact input. Necessary real-terminal/core/variant/field mappings remain explicit, and preview never writes history. See [ADR 0154](decisions/0154-automatic-form-previews-and-single-apply.md).

### Moving a selected wired assembly

Enclose the complete symbols, pins and wires, then drag any selected symbol body, pin or wire. Release commits the whole group in one undo step; Escape cancels. Owned pins and explicitly selected internal wires are deduplicated, so each wire moves once and retains its bends and real endpoint identities. Both attached ends of an explicitly selected wire must be carried by the group. Single-wire segment and free-end continuation gestures retain their existing behavior. See [ADR 0160](decisions/0160-complete-assembly-group-movement.md).

### Keeping parallel wires separated during a move

Move a device normally. Parallel orthogonal wires in a simple connector-to-connector corridor keep separate bend channels using the existing pin pitch. For a downward offset, the top wire leaves the fixed bank horizontally farthest, the middle less, and the bottom keeps the shortest straight lead. Generated fans leave at least 5 mm straight out of each connector before a bend. The order reverses for an upward offset and adapts to vertical banks. Small moves retain the minimum pitch too. Simple already-overlapping paths are repaired when the device is moved again.

Authored bends that already meet the clearance and rigid complete-group moves retain their geometry. Complex detours and free paths keep their existing endpoint-editing policy. If the corridor is too narrow, the preview asks for more room rather than committing overlapping channels. Electrical connectivity never changes, and one Undo restores the exact previous paths. This is local spacing, not a general obstacle router. See [ADR 0161](decisions/0161-parallel-wire-bend-spacing.md).

## Whole-object deletion and electrical tree consistency

Delete/Backspace on complete devices or whole wire routes removes their actual electrical objects and affected representations across views, clearing the functional and drawing tree entries together. Devices include real terminals and attached wires; cables ending at deleted equipment include their core inventory. Surviving equipment is retained. Deleting a core in a retained cable removes only that core and its invalidated pair/screen references; retained requirements survive and an incompatible complete manufacturer selection is cleared. One Undo restores exact identities, terminations, part state, numbering, cable construction, hierarchy links and drawing geometry. Redo reapplies the deletion. Pinned occurrence ownership rejects coherently. A selected wire section still performs its existing section cut, rather than whole-wire deletion.

**Remove from drawing** is a separate Edit/context-menu/command-search action for removing local representations while keeping real equipment and conductors. Published symbol/part/library definitions are retained by both operations. See [ADR 0162](decisions/0162-project-object-deletion.md).

Empty subsystem containers, including assemblies left after deleting their equipment, expose the same **Delete from project** command in the electrical tree. Selected empty children are removed before selected parents, with exact Undo/Redo and hierarchy-layout cleanup. Nonempty containers and pinned/ancestral instances retain their existing guards; deleting equipment does not implicitly erase its functional parent containers.

## Multi-wire segment nudge

Alt-click each wire span to select it; Alt-click it again to remove it from the group. Drag any selected span to shift all selected spans together. Horizontal spans move vertically and vertical spans move horizontally, using one shared drag offset. Attached pins stay fixed and local elbows adjust around them. Several spans of the same wire can be selected, including adjacent corners. Shift-click retains whole-object selection.

Escape cancels a drag and keeps the segment group; Escape again clears it. One Undo restores the entire move. A committed geometry change clears the old span indices. With a group selected, **Edit → Edit wire path** also offers shared exact X/Y offsets in the selected measurement unit. Whole-wire deletion and ordinary layout transforms are unavailable until the group is cleared. See [ADR 0163](decisions/0163-multi-wire-segment-nudging.md).


## Planned connector overview and wiring detail

A named connector may be shown as one cable attachment point or as individual
contact pins. An overview and a detail drawing refer to the same real connector,
cable, terminals and conductors; placing existing representations does not copy
equipment or wiring. The default core map matches unique identical references,
such as core 1 to pin 1, with Custom for explicit crossovers and unused ends.
Mapping and drawing edit one authoritative set of actual terminations. A collapsed
connector is not a terminal or a conductive bus. Unresolved contacts and explicit
no-connect intent remain distinct across all views. This is planned work governed
by the [connector and cable contract](electrical-topology.md#connectors-and-cable-attachments)
and the [delivery slices](roadmap.md#connector-and-cable-views).

### Drawing cables between connector symbols

Use **Wire** for connections. Click a cable connector symbol's attachment (or its
body), then click another cable connector. The halo names the cable target and a
live preview shows the cable. Contacts map by reference automatically. Escape
cancels without creating a cable or cores; Backspace returns to the start. Drawing
between connectors that already share a cable reuses that cable and its mapping.
Individual terminal pins keep drawing individual wires through the same tool.

Click empty canvas positions between the connectors to add cable bends. **Flip bend**
and Backspace work as for wires. Drag a cable span to offset it, or select the cable
and drag an interior bend handle. **Edit cable path…** offers exact segment and bend
coordinates and **Collapse section**. Ends stay attached to connector symbols;
these edits change only this sheet's geometry, preserving the cable and core map.
Connector moves carry the ends; moving both connectors together carries every bend.
Cancellation, save/reload and undo/redo preserve exact authored paths. Existing
straight depictions remain compatible until edited. Cable-to-pin fan-out is a future presentation: a single trunk may later split into routes for
its actual separate cores. Mixed targets currently explain this boundary and
require detailed symbols for individual wiring; they never create a common bus.


Cable depictions expose the same **Drawing colour**, **Stroke width**, **Line style**
and named-style controls as wire routes. These properties belong to the current
view; resetting restores normal view/style/project inheritance. Physical cable and
core colour descriptions remain separate. New cables copy the wire route creation
preset. Alt-click toggles cable spans into a nudge group, including spans from
multiple cables or a mixture of cables and wires. Drag a selected span for a shared
offset, or use **Edit cable path…** / the registered path editor for exact group X/Y
offsets. Horizontal spans use Y, vertical spans use X, attached ends stay fixed,
and undo restores the complete original geometry. Escape cancels a drag, then
clears the span selection. See decision 0170.


### Moving object labels

Click the designation or caption text itself to select a symbol, terminal or cable
label. Drag it independently with the normal grid snapping, or use **Move precisely…**
for exact coordinates. Escape cancels the current drag. Undo/redo and save/reload
retain the exact placement. The owning symbol, pin or cable geometry stays fixed;
label text stays linked to its owner and updates when the object is renamed.
Moving an owner carries its labels, and selecting an owner together with its label
does not move the label twice. Each representation/view keeps its own offsets.
Symbol-library pin identifier defaults remain separate from this sheet-local
placement. See [decision 0171](decisions/0171-live-object-label-placement.md).

### Draw a cable between ordinary single-contact symbols

Place two symbols with one pin each. The library includes **Generic 1-pin connector**.
Choose **Cable** on the Drawing or Electrical ribbon. Click the first symbol or
its pin, click any bends, then click the second symbol or pin. The cable starts
with zero cores. **Wire** on the same pins creates a conductor.

For a three-pin XLR assembly, draw the detailed connectors X1 and X2 and their
wires. Place X3 and X4 as single-contact symbols and draw the overview cable
between them. Right-click X3, choose **Connectors and cable attachments…**, and
select X1 under **Detailed connector**. Repeat for X4 and X2. The overview
captions now follow the selected connectors. Assignment also works before
drawing the cable. Detailed devices can be on other sheets.

**Reports → Project diagnostics** lists unassigned ends and discrepancies with
the detailed wiring. Drawing, assigning and saving an unfinished overview are
supported. Crossed pin numbers are valid when their wires reach the assigned
opposite connector. Explicitly unused contacts are omitted from the missing-wire check.

Right-click a routed wire between two single-contact symbols and choose **Convert
wire to cable**. The conductor becomes a core and the cable follows the same path.
**Convert cable to wire** converts an empty overview or one with a compatible
single core. Multi-core construction and referenced assemblies require explicit
editing in **Cables and cores**. Each conversion is one undo operation.

### Copy and paste sheet objects

Select the objects and choose **Edit → Copy**, then **Edit → Paste**. The canvas
shortcuts are Ctrl+C and Ctrl+V on Windows and Linux, or Command+C and Command+V
on macOS. The same actions appear in the drawing object's right-click menu.
Paste works across sheets in the current open project. Each paste selects the
copies, starting 5 mm to the right and down from the originals. Further pastes
from the same copy advance another 5 mm. Drag to position the group and use
Undo to reverse each paste in one step.

Devices, cables and numbered wires receive the next available designation or
number, preserving the prefix and leading zeros. For example, when X009 and
X010 exist, a copy of X009 becomes X011. Terminal numbers, cable core marks
and literal annotation text retain their values. Copying a cable includes its
endpoint symbols and cores. Copying an overview with a detailed assignment
duplicates its assigned device, even when that device's detailed symbol is
on another sheet. Select the detailed symbols and routes as well to duplicate
their drawing geometry. Wires connect to copied pins or anchors, and ends
outside the copied drawing selection become free. Copying a live caption
copies its owner.
