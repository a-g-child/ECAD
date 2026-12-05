# 2D CAD drawing and geometry editing specification

Design target supplied for shared drafting. The [capability checklist](implementation-checklist.md) records delivered behaviour and the [roadmap](roadmap.md#shared-precision-drafting) tracks implementation order.

## Drafting usability phase

The next phase focuses on the decisions people make while pointing, typing and selecting. The [current drawing reference](drawing-workflows.md#current-drawing-tools-and-gestures) documents shipping gestures. The following sequence defines intended changes. A designer should be able to predict the next click, supply an exact dimension and recover from a mistaken gesture using the canvas.

### Shared interaction contract

| State | Feedback and expected action |
| --- | --- |
| Idle | Show authored geometry. Keep the status area available for the current command or selection. |
| Preselection | Highlight the eligible target beneath the pointer in amber. Use a short scope label when a span, endpoint or whole object could be confused. Moving away clears the cue. |
| Selected | Keep the selected extent visible when the pointer leaves. Show grips on editable geometry. Distinguish a selected section from the rest of its route. |
| Editing | Highlight the active grip or vertex and show the prospective shape and fixed reference. Release commits one edit. Escape restores the starting geometry. |
| Command active | Show the tool name, the next requested input and a live preview. A compact command inspector owns operation options. The object inspector owns properties of committed geometry. |
| Snap acquired | Show a geometric marker, target name and source where useful. A snap can coexist with an active command. Invalid targets need a reason, and protected geometry needs an identifiable locked state. |

Use theme roles for feedback, screen-sized grips, and shape or text as a second cue for colour. Keyboard focus and text composition take precedence over canvas shortcuts. Keep hover, inferred relationships, command parameters and preview geometry transient. Capture validated proposals for commit and undo using the existing document commands.

### Delivery sequence and checks

| Order | Work | Observable completion check |
| --- | --- | --- |
| 1. Preselection | Extend existing hit targets and rendering. Begin with vector outlines in the three editors. Next cover handles, overlapping candidates and electrical scope, respecting tool eligibility. | Hover, select, drag, cancel and move away. The cue matches what the click would affect. Hover leaves selection, saved appearance and history intact. |
| 2. Dynamic dimensions | Reuse two-point placement and the existing exact unit controls. Start with rectangles across all three editors. Show width and height after the first corner. Typing edits the first field, Tab advances, and Enter places. Lock one dimension while the pointer drives the other. Extend to line length/angle, circle radius/diameter and polygon sides/radius/angle. | Place 20 × 10 mm without opening another surface. Repeat in the other direction and with width locked. Pointer, fields and preview agree. Escape discards the whole proposal. |
| 3. Commands and repetition | Synchronise parameters between dynamic input and a modeless command inspector. Present the next step in the status bar. Add repeat-last through the action registry and a per-workspace repeat preference. Apply the pattern to precise Move offsets, rotation and interactive chamfer. | Place two rectangles, undo just the second, cancel a partial third, then repeat the last command. Move artwork by exactly 5 mm from a visible reference. |
| 4. Snaps and drafting aids | Extend the existing candidate resolver with screen-space acquisition and release thresholds, source highlighting and markers. Retain cycling and temporary suppression. Add temporary horizontal/vertical and alignment guides first, then parallel, perpendicular, tangent, coincident, concentric and equal-length/radius suggestions. Expose visual grid, snap grid, object snap, Ortho, Polar, inference and applicable pin grid in the status area, with per-workspace settings. | Traverse competing targets slowly at two zoom levels. The chosen target stays stable, is identifiable, and can be overridden. Suppressed or numeric placement commits the intended point. |
| 5. Wire scope and consequences | Trial single-click span, double-click route and tree selection for the whole wire. Distinguish endpoints, junctions and connected branches through hit feedback, inspector and context menu. Preview a cut using actual topology to identify surviving pieces, free ends, terminals and affected junctions. Compute the preview from the candidate edit. | Before Delete, a designer can identify the exact span and consequences. A routine cut completes directly. Ambiguous electrical changes require resolution. Undo restores geometry, branch connectivity and core assignments together. |
| 6. Editor consistency | Compare shape placement, move, grips, keyboard handling and snap feedback side by side. Put shared behavior in the existing drawing controls and use explicit workspace capabilities for differences. | The rectangle task uses the same gestures on sheet, symbol and template. Template table hit priority and symbol pin ownership survive. |
| 7. Symbol productivity | Show insertion origin, artwork and pin-grid spacing, temporary axes and editable dimensions. Offer independent visibility and pickability for artwork, pins, text, construction lines and dimensions as those categories become available. | With pins visible but excluded from selection, reshape overlapping artwork. Then place five equally spaced pins and wire the published symbol on a sheet. |
| 8. Construction and locks | Add nonprinting construction references and explicit local locks for position, size or orientation. Distinguish stored locks from temporary numeric locks. Defer a persistent multi-object constraint solver until real tasks justify it. | Reopen a locked object and identify what can move. Verify that reference guides stay out of the finished drawing. |

A wire-scope problem observed in baseline testing can bring the fifth item forward. New fillet, offset, array and arc commands inherit this interaction contract when their geometry is available.

### Implementation starting points

The shared two-point and path tools already handle pointer gestures and cancellation. The shape and path inspectors already convert exact lengths and expose grips. Extend those components to present one draft to both the cursor fields and command inspector. Keep the template adapter responsible for paper coordinates and the symbol adapter responsible for pin rules. For wires, the existing section selection, cut preview and join validation own the electrical consequences. Use those results in feedback. Geometric coincidence alone cannot author a junction.

### Baseline and repeat observation

Recruit CAD users unfamiliar with ŒCAD. Give each the same starting drawing, units and task wording. Observe the first unassisted attempt, then repeat on the revised build. Record completion, time spent looking for controls, extra clicks or menus, prompts requested, unexpected selections, accidental electrical changes, and recovery or undo steps. Mark unavailable commands as capability gaps so they do not count as failed discovery.

- Draw a 20 × 10 mm rectangle on a sheet and in a template, a 25 mm horizontal line, and a circle tangent to a line. Move the rectangle 5 mm. Align three symbols. Exercise a 2 mm fillet once available.
- Cut the upper span of a wire. Ask what will disappear before Delete. Move a route at a T, reconnect a floating end and undo. Inspect branch connectivity after each edit.
- Place five equally spaced symbol pins. Edit artwork beside a pin, cancel partway through a resize, and check the placed symbol against the sheet grid.

Use browser tests for precise input, focus, cancellation, selection and undo. Observe people for discoverability. Profile pointer movement on a representative large drawing before introducing additional spatial indexes. No observed baseline timings or task-success rates have been recorded yet.

Chromium checks passed for exact schematic dimensions, template width locking with pointer-driven height, and edge resize with Undo in both editors. Symbol checks passed for off-grid pin location, independent schematic pin snapping, artwork reshaping with Undo, and routing between placed symbol pins. The five-pin Chromium exercise uses a 5 mm pin grid with finer artwork coordinates, cancels a live resize beside the pins, then publishes and places the symbol twice. Each matching pair of terminals connects with one straight span. First-use observation is still pending.

#### Wire-at-a-T exercise

Start with a T junction and one extra branch with a bend. Ask the designer to remove only the final span of the extra branch, predict which wire end will be freed and how many ends will remain at the junction, then reconnect the freed end. Ask them to undo the reconnect and then the cut. Record their prediction before Delete, where they looked for it, and whether they found the free-end grip without prompting.

The Chromium wire-join workflow exercises this sequence with four initial ends at the junction. It checks the prediction of three remaining ends against the result, verifies the other branches retain their geometry and terminal connections, and checks reconnect and both undo steps. The exercise uses **Select other…** at a shared stroke and verifies that an obscured wire remains the target when selecting its segment. First-use observation is still pending.

## 1. Objective

Develop a comprehensive, precision-oriented 2D drawing and geometry editing system consistent with conventional CAD applications.

The system shall move beyond basic graphical object placement and provide structured geometric primitives, precise dimensional input, object snapping, direct geometry manipulation and standard CAD modification operations.

The drawing system shall be reusable across:
- Symbol definitions.
- Schematic artwork.
- Drawing templates.
- Title blocks.
- Connector illustrations.
- Cable and harness drawings.
- Mechanical layout drawings.
- General annotations.
The implementation shall use the established ŒCAD design system and shared interface components.

Electrical connectivity and graphical geometry shall remain distinct but appropriately integrated.

## 2. Shared geometry architecture

Introduce or extend a common 2D geometry model shared across application workspaces.

Native geometry types shall include:
- Point.
- Line.
- Polyline.
- Rectangle.
- Rounded rectangle.
- Circle.
- Arc.
- Ellipse.
- Elliptical arc.
- Regular polygon.
- Spline or Bézier curve.
- Text.
- Composite group.
Geometry objects shall preserve their native geometric definitions rather than being permanently flattened into arbitrary paths during creation.

A common rendering representation may be generated from the native geometry model.

Each object shall have a stable identity, geometric properties, appearance properties and applicable transformation data.

The geometry system shall support explicit conversion between compatible object types.

## 3. Drawing commands

Line
Support creation using:
- Two points.
- Start point, length and angle.
- Horizontal or vertical orientation.
- Continuous line creation.
Polyline
Support:
- Multiple connected segments.
- Open and closed paths.
- Straight and curved segments where supported.
- Undo last segment during creation.
- Closing the path through snapping or an explicit command.
Rectangle
Support:
- Two opposite corners.
- Centre and dimensions.
- Width and height input.
- Rotated rectangles.
- Optional rounded corners.
Circle
Support:
- Centre and radius.
- Centre and diameter.
- Two-point diameter.
- Three-point circle.
Arc
Support:
- Three-point arc.
- Centre, start point and endpoint.
- Centre, radius and angular extent.
- Start point, endpoint and radius where geometrically valid.
Ellipse
Support:
- Centre and major/minor radii.
- Bounding dimensions.
- Rotation.
Polygon
Support:
- Configurable side count.
- Centre and radius.
- Inscribed and circumscribed construction.
- Rotation.
Spline
Support editable control points and appropriate curve handles.

Spline creation may be introduced after the core drafting functionality is established.

## 4. Selection system

Provide a consistent selection system supporting:
- Single-object selection.
- Multi-object selection.
- Additive and subtractive selection.
- Window selection.
- Crossing selection.
- Select all.
- Selection filtering.
- Selection cycling for overlapping objects.
- Selection through the object hierarchy.
- Selection through graphical views.
Window selection should follow conventional CAD behaviour:
- Left-to-right selection selects fully enclosed objects.
- Right-to-left selection selects enclosed and intersecting objects.
Selected objects shall be clearly highlighted without permanently altering their appearance properties.

Hover highlighting shall be visually distinguishable from selection.

## 5. Direct geometry editing

Selected geometry shall expose appropriate editing handles.

Handle types shall include:
- Endpoints.
- Midpoints.
- Vertices.
- Corners.
- Centres.
- Radius handles.
- Rotation handles.
- Curve control points.
- Curve tangent handles.
Handle behaviour shall be specific to the native geometry type.

For example:
- Dragging a circle radius handle changes its radius.
- Dragging a rectangle edge changes its width or height.
- Dragging a polyline vertex changes the associated segments.
- Dragging an arc endpoint changes its angular extent.
Provide separate object transformation and sub-object geometry editing modes where necessary.

Handle manipulation shall support snapping, numeric input, live preview and cancellation.

## 6. Object transformations

Provide standard transformation commands:
- Move.
- Copy.
- Rotate.
- Mirror.
- Scale.
- Stretch.
Transformation commands shall support:
- User-defined reference points.
- Relative X and Y offsets.
- Absolute coordinates.
- Numeric rotation angles.
- User-defined rotation centres.
- Uniform scaling.
- Non-uniform scaling where geometrically appropriate.
- User-defined mirror axes.
- Repeated copying.
- Live graphical preview.
Transforms that cannot preserve the native geometry type shall require an appropriate conversion or be rejected with a clear explanation.

For example, non-uniform scaling of a circle may require conversion to an ellipse.

Electrical objects shall be subject to additional connectivity and placement rules.

## 7. Geometry modification operations

The sheet editor implements these five operations for straight graphical lines under **Draw → Modify**. Trim and extend use finite boundaries. Line-to-line fillets use a three-point circular arc, chamfers use equal setbacks, and offset creates a parallel copy. Unequal or angle-defined chamfers, and modification of general curves remain future work.

The broader geometry requirements follow.
Trim
Remove selected portions of geometry using valid intersection boundaries.
Extend
Extend compatible geometry to a selected boundary.
Fillet
Create a tangent arc between compatible geometric entities using a specified radius.
Chamfer
Create a bevel between compatible geometric entities using specified distances or distance and angle.
Offset
Generate parallel or concentric geometry at a specified distance.

Support selection of the offset side.
Split
Divide geometry at a specified point or intersection.
Join
Combine compatible connected segments into a continuous geometric object.
Close path
Close an open polyline or path.
Reverse path
Reverse the direction of a path or ordered segment sequence.
Explode
Convert composite or native geometry into appropriate constituent entities where supported.

Modification tools shall validate their geometric inputs and preview the resulting geometry before committing changes.

Invalid or ambiguous operations shall not silently corrupt geometry.

## 8. Arrangement and grouping

Provide standard arrangement commands:
- Align left.
- Align right.
- Align top.
- Align bottom.
- Align horizontal centres.
- Align vertical centres.
- Distribute horizontally.
- Distribute vertically.
- Equal spacing.
- Bring forward.
- Send backward.
- Bring to front.
- Send to back.
- Group.
- Ungroup.
Alignment and distribution shall support a defined reference object or selection bounds.

Groups shall preserve the identities of their constituent objects.

Users shall be able to edit group contents without necessarily dissolving the group.

## 9. Arrays and repeated geometry

Provide rectangular, linear and circular array tools.

Array properties shall include:
- Number of instances.
- Row and column counts.
- Horizontal and vertical spacing.
- Direction.
- Rotation centre.
- Angular spacing.
- Total angular extent.
Arrays shall support live preview.

An initial implementation may create independent duplicated objects rather than persistent associative arrays.

Where electrical connection points are included, duplication shall generate unique identities and require appropriate reference numbering.

## 10. Grid system

Separate visual grid configuration from geometry snapping and electrical placement requirements.
Visual grid
Controls the displayed background reference grid.
Drawing snap grid
Controls general graphical object placement and editing increments.
Electrical connection grid
Defines valid electrical connection point positions.

Each grid shall support independent configuration where appropriate.

The visual grid should adapt its displayed density to the current zoom level without silently changing the configured snap increment.

Electrical connection grid rules shall remain enforceable independently of general graphical snap settings.

## 11. Object snapping

Introduce geometry-aware object snapping.

Supported snap types shall include:
- Endpoint.
- Midpoint.
- Centre.
- Intersection.
- Perpendicular.
- Tangent.
- Quadrant.
- Nearest point.
- Electrical connection point.
- Origin.
- Construction geometry.
Each snap type shall have a recognisable graphical indicator.

Object snapping shall support:
- Individual snap-type enablement.
- Global snap enablement.
- Temporary snap overrides.
- Configurable screen-space acquisition tolerance.
- Deterministic candidate prioritisation.
- Cycling between ambiguous snap candidates where practical.
Snap calculations shall operate on the underlying geometry rather than its rendered pixel representation.

Electrical connection points shall receive appropriate priority when performing electrical connection operations.

## 12. Orthogonal and polar drawing

Provide an orthogonal drawing mode that constrains movement to horizontal and vertical directions.

Provide polar tracking using configurable angular increments.

Suggested angular increments include:
- 15 degrees.
- 30 degrees.
- 45 degrees.
- 90 degrees.
- Custom angles.
Display temporary tracking guides during drawing and transformation operations.

Support temporary keyboard overrides.

## 13. Dynamic numeric input

Introduce cursor-adjacent numeric input during drawing and modification operations.

Dynamic input shall support:
- Absolute coordinates.
- Relative coordinates.
- Length.
- Angle.
- Width.
- Height.
- Radius.
- Diameter.
- Rotation.
- Offset distance.
The relevant fields shall depend on the active command.

Users shall be able to alternate between graphical input and numeric input during the same operation.

Tab should cycle between active input fields.

Enter should confirm the current operation or construction step.

Escape should cancel the active operation or uncommitted construction step.

Numeric input shall use the active drawing units.

## 14. Geometry property inspector

Replace generic geometry data fields with context-sensitive property controls.

Each native geometry type shall expose appropriate editable properties.

Examples:
- Line: endpoints, length and angle.
- Rectangle: position, width, height, rotation and corner radius.
- Circle: centre, radius and diameter.
- Arc: centre, radius, start angle and sweep angle.
- Ellipse: centre, major radius, minor radius and rotation.
- Polygon: centre, radius, side count and rotation.
- Polyline: vertices, segments and closed state.
Use shared numeric spin boxes with appropriate unit suffixes, precision and increments.

Dependent properties shall remain synchronised.

For example, editing circle diameter shall update radius.

The inspector shall clearly define which reference point remains fixed when dimensional properties are changed.

## 15. Vertex and segment editing

Replace raw multiline vertex coordinate fields with structured vertex and segment editors.

Provide a tabular vertex editor supporting:
- Vertex index.
- X coordinate.
- Y coordinate.
- Segment type.
- Applicable curve parameters.
Support:
- Adding vertices.
- Inserting vertices between existing vertices.
- Removing vertices.
- Reordering vertices where valid.
- Reversing path direction.
- Opening and closing paths.
Selecting a vertex or segment in the table shall highlight the corresponding graphical element.

Graphical editing shall update the table immediately.

Closed paths should be represented through an explicit closed-state property rather than requiring duplicate start and end vertices.

## 16. Appearance properties

Provide a common appearance inspector for graphical geometry.

Supported properties shall include:
- Stroke colour.
- Stroke width.
- Line type.
- Line cap.
- Line join.
- Fill enablement.
- Fill colour.
- Opacity.
- Optional hatch or pattern fill.
- Drawing layer or style assignment.
Line types should include solid, dashed, dotted, centreline and construction line.

Appearance properties shall support named styles and inherited values where appropriate.

Multi-selection shall support editing shared appearance properties.

Geometry properties and appearance properties shall remain independent.

## 17. Construction and reference geometry

Support non-printing reference geometry for precision drawing.

Reference geometry may include:
- Construction lines.
- Reference points.
- Horizontal and vertical guides.
- Reference axes.
- Symbol origin.
- Alignment guides.
Construction geometry shall support snapping and geometric referencing.

Construction geometry shall not appear in normal drawing exports unless explicitly enabled.

## 18. Measurement and inspection

Provide measurement tools for:
- Point-to-point distance.
- Horizontal distance.
- Vertical distance.
- Angle between entities.
- Radius.
- Diameter.
- Object length.
- Bounding dimensions.
- Coordinates.
- Area of valid closed geometry.
Measurement results shall use the active drawing units.

Temporary measurement graphics shall not modify the drawing.

Persistent dimension annotations may be introduced separately.

## 19. Optional geometric constraints

The initial drawing system shall not require a full parametric constraint solver.

The architecture should nevertheless allow future introduction of geometric constraints, including:
- Horizontal.
- Vertical.
- Coincident.
- Parallel.
- Perpendicular.
- Tangent.
- Concentric.
- Equal length.
- Equal radius.
- Fixed position.
- Symmetry.
Dimensional constraints may be introduced later.

Drawing aids such as orthogonal snapping shall remain distinguishable from persistent geometric constraints.

The introduction of constraints shall not make ordinary unconstrained drawing unnecessarily difficult.

## 20. Electrical connection point integration

Electrical connection points shall remain semantic electrical objects rather than ordinary graphical points.

The drawing system shall support:
- Placement on the electrical connection grid.
- Connection point orientation.
- Stable terminal identity.
- Graphical connection point indicators.
- Alignment and distribution of connection points.
- Sequential reference numbering.
- Repeated connection point placement.
- Validation of electrical placement rules.
Moving symbol artwork shall not silently move unrelated electrical connection points.

Transforming a complete symbol shall preserve the intended relationship between artwork and connection points.

Electrical transformations shall respect existing project connectivity and revision rules.

## 21. Symbol origin and insertion point

Each symbol definition shall support an explicitly defined insertion origin.

The symbol origin shall:
- Be visible during symbol editing.
- Support snapping.
- Be repositionable through a dedicated command.
- Define the symbol placement reference.
- Remain consistent across rotation and mirroring.
Changing the origin of an existing published symbol shall be treated as a potentially significant revision change.

The editor shall provide a preview of the symbol relative to the schematic connection grid.

## 22. Drawing layers

Introduce or extend drawing layers where appropriate.

Layers should support:
- Visibility.
- Locking.
- Default appearance.
- Print and export visibility.
- Selection filtering.
Possible layer categories include:
- Symbol artwork.
- Electrical connection points.
- Text and annotations.
- Construction geometry.
- Mechanical outlines.
- Dimensions.
Electrical semantics shall not be determined solely by drawing layer membership.

## 23. Command interaction

Drawing commands shall follow a consistent command lifecycle:
1. Activate command.
2. Request required geometry or reference input.
3. Display graphical preview.
4. Accept additional parameters.
5. Validate operation.
6. Commit or cancel.
7. Return to selection or repeat the command.
The status bar shall communicate the current command and expected next action.

Context menus shall expose relevant options for the active command.

Frequently used commands shall support configurable keyboard shortcuts and global command search.

## 24. Undo and redo

Each completed drawing operation shall form a coherent undo transaction.

Continuous mouse dragging shall not create individual undo entries for every intermediate movement.

Multi-object operations shall be undoable as a single transaction.

Cancelled operations shall restore the original geometry and shall not leave partial objects or invalid electrical references.

## 25. Numerical precision

Geometry calculations shall use an appropriate high-precision coordinate representation.

Internal storage units shall remain independent of displayed engineering units.

Unit conversion and repeated transformations shall not introduce unnecessary cumulative rounding errors.

The geometry system shall define consistent tolerances for:
- Point coincidence.
- Intersection calculations.
- Parallelism.
- Tangency.
- Path joining.
- Degenerate geometry detection.
Geometric tolerance shall remain distinct from the screen-space tolerance used for mouse selection and snapping.

## 26. Rendering and performance

The geometry rendering system shall support:
- High-quality vector rendering.
- Smooth zooming and panning.
- Consistent line rendering.
- Efficient hit testing.
- Selection highlighting.
- Temporary preview geometry.
- Adaptive grid rendering.
- Large drawing object counts.
Rendering shall remain responsive during interactive editing.

Editing handles, snap indicators and temporary guides should retain appropriate screen-space sizes independently of drawing zoom.

## 27. Persistence and compatibility

Existing drawing objects shall remain readable.

Migration to native geometry types shall preserve existing geometry, appearance and electrical associations.

Existing arbitrary paths shall not be automatically converted into native primitives unless their geometry can be preserved reliably.

Stable object identities shall be maintained during compatible geometry edits.

Symbol revision history and project-level symbol references shall remain intact.

## 28. Acceptance criteria

The drawing system shall be considered successful when:
- Users can create geometry through graphical or precise numeric input.
- Native geometric objects expose appropriate dimensional properties.
- Geometry can be edited directly using graphical handles.
- Standard CAD transformation and modification tools are available.
- Object snapping works independently of the visual grid.
- Electrical connection grid rules remain enforceable.
- Polyline vertices can be edited graphically and through structured tables.
- Drawing operations provide live previews and coherent undo behaviour.
- Drawing and electrical objects retain their respective semantics.
- The same geometry editing components are reusable throughout the application.
- Existing drawing and symbol functionality is preserved.
- The application provides a precision drafting experience rather than a basic paint-style drawing interface.
