# First electrical authoring workflow

New project, variable-pin symbols/mappings, placement/inspection, Wire connection creation, connector snapping, drawing-only deletion and direct orthogonal segment editing are implemented. Desktop wire-list CSV export is implemented with captured freshness/native output/browser download. Explicit conductor-first routing and navigable draft diagnostics are implemented. Interior route vertex handles are implemented under R3; explicit all-view electrical endpoint review is also implemented. See [roadmap R1/R3](roadmap.md#ordered-work), [current capability/evidence](implementation-checklist.md) and [ADR 0069](decisions/0069-first-electrical-authoring-workflow.md). This intermediate acceptance does not complete the original hierarchy/manufacturer/Git milestone.

## Acceptance example

Start a new, unsaved project with one template-backed schematic sheet. Place generic devices `-X1` and `-X2`, each with terminals `1` and `2`. Connect `-X1:2` to `-X2:1` with one conductor and an orthogonal route. Move a device and edit the route while keeping its electrical attachments. Inspect the two unconnected terminals as valid drafts, save/reopen, undo/redo a meaningful edit, and export a wire list naming the actual endpoints.

There must be two devices, four terminals and one conductor regardless of the number of symbols, routes or reports displaying them. Fixture identities are explicit; production identities come from the existing fallible generator. Names and terminal numbers are labels, not IDs. No manufacturer part, cable definition, subsystem, automatic router or finished symbol library is required for this intermediate example.

## Operations and undo boundaries

| User operation | Authoritative result | Commit/history boundary |
| --- | --- | --- |
| New project | Fresh project identity, initial drawing package, bundled saved default template, one sheet and source view; no demo equipment | New unsaved session after existing dirty-session guards; initial structure is its baseline, not edits in the previous project's undo |
| Place generic device | One Device with its terminals, one symbol representation and mapped terminal anchors in the captured view | Validate the complete proposal, then one project transaction; cancellation creates no device, definition import, anchor or history entry |
| Place another representation | A new symbol/anchor placement of an explicitly selected existing device | One representation transaction; no new device or terminal identities |
| Connect terminals | One new Conductor plus its complete DrawingRoute between selected real-terminal anchors | One transaction; finish creates both, Escape/invalid finish creates neither |
| Route existing conductor | One route of a selected existing conductor in the captured view | Existing `drawing.route.create` semantics; no electrical creation; the existing one-route-per-conductor-per-view rule remains |
| Move a device representation | Representation origin plus all its owned anchors and the deduplicated union of touching routes | One exact localized layout transaction; no electrical assignment changes |
| Edit route geometry | One existing whole route's vertices/segments | One exact route edit; attached endpoints remain controlled by their mapped anchors |
| Export wire list | Derived CSV of the captured electrical model | No project command/history/checkpoint change; explicit destination and freshness check |

User actions are registered centrally. Do not treat this plan as an API registry: resolve actual action IDs in `action_defaults.rs`. Preserve the existing W binding and geometry-only meaning of `drawing.route.create`; any later binding change needs a keymap compatibility decision. The visible Wire tool has its own connection workflow. W, Edit → Route existing conductor, Drawing → More… and command search now open the conductor-first chooser. It lists exact conductor IDs and endpoint labels, explains unavailable free-end/self-loop/unplaced cases, and immediately selects an existing same-view route without editing history.

## Device, symbol and terminal ownership

A plain generic Device remains the electrical occurrence and owns its real terminals. Do not add manufacturer/ratings/device-definition schemas solely to draw the first generic device. Saved symbols now support variable pin counts, shared artwork and editable local pin presentation. The two-pin block is an acceptance fixture rather than a schema restriction; full device/part catalogues remain later scope.

Keep these implemented ownership boundaries distinct:

- A project-bundled immutable symbol revision: stable definition/revision IDs, definition-local pin IDs, drawing content, local origin and pin positions. It contains no project device/terminal IDs and no resolved project designation.
- A placed representation: stable representation ID, exact symbol pin, existing DeviceId, ViewId, source-space origin, appearance and explicit pin-to-terminal/anchor mappings.
- A TerminalAnchor: the existing view-local placement referencing a real TerminalId. A representation owns the anchors for its pins; standalone legacy anchors remain supported.

Each symbol pin maps exactly once to a terminal owned by that device, with one distinct anchor in the same view; current mappings cover every device terminal. Pin captions do not perform the mapping. Surviving definition-local pin identities must remain stable across future revisions. Multipart symbols, optional pins and mapping subsets require explicit later contracts; variable counts alone do not implement them.

Representation placement uses checked origin/pin geometry. Local pin coordinates plus the representation origin determine its anchor positions using checked integer arithmetic. Existing persisted anchor positions are checked projections of that placement, not a separately editable origin. Generic anchor edits must not detach an owned pin from its symbol. Device movement updates the representation, every owned anchor and touching routes coherently, preserving exact prior geometry for undo. Representation transforms beyond this first contract must be unavailable until they update pin/route geometry correctly.

Keep electrical ownership and graphical placement separate: a second representation references the same device; removing a route does not remove its conductor; removing a representation does not remove the device. Reject representation removal while routes use its anchors, with an explanation to remove/review the routes first. Connected electrical deletion and retermination continue to use existing core guards. The explicit endpoint review accounts for every affected view, including hidden views; each route requires a same-view target anchor, exact free-end retention on disconnect, or explicit removal.

Do not store symbols in template or electrical-subsystem revision bodies. Reuse common text attributes, primitive geometry/rendering, property controls and gesture infrastructure through real symbol adapters. Extract a neutral shared content carrier only where the first symbol implementation and existing editor supply actual consumers; do not introduce a generic CAD plugin/schema framework. The implemented symbol editor uses these saved-body/shared-shell contracts; future editors must extend the same modules through actual adapters.

## Connection and route interaction

The Connect terminals tool has an explicit sequence: choose source pin, accept any intermediate vertices, choose destination pin, review the validated final proposal, commit once. A pin is selected by stable anchor/terminal identity. Snapping to a path, printed number or coincident coordinate is not a terminal selection and never creates a junction.

The source is A and destination B for this proposal; click order does not imply electrical signal direction. The first tool requires two different terminal identities and does not create partially attached conductors from an empty-space finish. Existing free-end and self-loop documents remain valid and preserved; authoring those cases is a separate extension. Selecting the source again is not a successful finish.

The default route is orthogonal. Show one deterministic elbow orientation and an explicit alternate orientation; accepted vertices remain fixed. Validate final integer geometry in Rust. Pointer previews may coalesce, but accepted clicks retain their coordinates and the final destination identity. Finish drains the latest relevant preview and commits its closed token, never an earlier valid hover. Escape removes all transient state and preserves redo. Reuse the working preview queue/path-key/snap modules rather than copying their input machinery.

If a conductor already connects the selected terminal pair, offer Route existing or an explicit Create another conductor choice. Never silently pick one of several conductors, merge by geometry or change an existing cable's core membership. The first workflow creates a standalone conductor; cable/core authoring follows its own later contract. Before committing, validate endpoint identity, selected anchor/view, electrical ownership and all existing route restrictions.

Route existing begins by explicitly choosing the conductor, then selecting the applicable A/B anchor placements in the view. It must not create a duplicate when that view already contains a route; select the existing route for editing instead. Other views retain independent route geometry.

The numeric whole-path editor and direct orthogonal segment drag expose existing route operations; interior vertex handles now expose local waypoint moves; waypoint insertion/removal UI remains an extension. Use explicit handles/modes for sub-element edits; keep attached endpoints read-only through route handles. A geometry edit preserves ConductorId and A/B anchor identity. Reconnection is not disguised as dragging an endpoint; its all-view electrical proposal uses the separate Review wire endpoints action ([ADR 0093](decisions/0093-reviewed-conductor-termination-changes.md)).

## Inspector and validation

Use shared inspector sections and atomic field completion. Clearly distinguish device designation, terminal number, representation appearance and route/conductor identity. Editing a designation updates all its representations and report projections; text styling affects drawing appearance only. A representation's device designation should be a typed live projection, not copied free text. A terminal's printed number remains linked to the actual terminal.

Reports → Project diagnostics and Drawing → More… list unconnected terminals and free conductor ends as intentional draft information. Each item offers explicit sheet/anchor or route locations, plus electrical inspection when no sheet placement exists. Structured categories also identify both-free conductors once while preserving both ends, and retain empty cable groups. Captured links open the existing endpoint review or the exact owning/empty cable review without substituting current selection. Navigation validates typed identity/revision before changing selection, opens the guarded sheet destination and centres the selected geometry. Invalid references/mappings remain errors rejected by edit/load validation; they are never downgraded to draft information. Symbol draft publication errors retain their separate navigable validation surface. Core-invalid dangling references must still reject committed edits. Summary end counts remain independent of diagnostic row counts and drawing copies; an all-free cable is nonempty when it owns real cores. Diagnostics retain typed targets for navigation and their captured project revision; stale results are labelled/refreshed rather than applied to current selection by display name. Do not invent electrical role/rating checks while those engineering fields are absent from the model.

The existing property registry owns supported fields and restrictions. Add representation/pin/mapping properties with their actual model fields; maintain mixed applicability, inheritance and one-step atomic undo. Extend shared text controls/rendering rather than building special device/terminal font widgets.

## Lifecycle, bridge and persistence

The first desktop continues to host one project. New project uses a reviewed lifecycle operation protecting both the current project and any retained template draft. Cancel keeps their full sessions/history intact. Allocate and validate a complete new candidate before replacing the old session; failure leaves the old one recoverable. The new project has no filesystem destination until explicit Save as and does not overwrite the demonstration or a fixed temporary filename. Reuse saved built-in template bundling; do not publish a library revision when creating a project.

For this first host slice, resolve and close a retained template editor through its existing Save revision/Discard/Cancel lifecycle before project replacement. Do not silently move its project-captured operations into the new project or add multi-editor suspension behavior as part of New project.

Every asynchronous authoring proposal captures the current runtime project identity, session revision, sheet/view, selected definition revision and exact target IDs. The first single-project bridge must validate that captured project/session; future multi-project transport must name the runtime handle rather than infer the active project. Reject requests/replies for replaced or closed sessions. Do not claim native multi-project support from this preparatory target capture.

Preview objects and unsaved field text remain transient. Native close/quit, New/Open/Save as and editor switching must protect in-flight tools, imports and invalid inspector input through the existing guards. Share one monotonic input stream and one dispatcher with native/menu/keyboard paths. Text/IME/local undo keeps its current protection.

Add symbol and representation records through distinct domain, storage and bridge types. Use a strict new project format version only when the new content is persisted; retain older canonical output when those features are absent where compatible with existing format policy. Legacy projects keep their standalone anchors/routes and never receive invented devices or symbol mappings on load. Bundle required symbol bodies so reopening/rendering does not require a library path. Rebuild and validate derived ownership/route indexes during load.

Project commands retain localized exact inverses. Device placement orders definition import, device, representation and anchors coherently; connection orders conductor then route. Validate the complete candidate and commit through the existing application transaction boundary. Rollback/Undo removes only newly imported unused bodies; already bundled equal bodies are no-ops. Failed saves preserve drafts, history and checkpoints. Published library bodies remain outside project undo.

## CSV integration

Wire list is the first implemented desktop file export; it reuses the existing encoder and captured electrical source. Include readable device/terminal designations alongside stable IDs using the current report schema. The original CSV format keeps conductor IDs; the explicit numbered format now adds real optional project wire numbers. The separately selected physical format exports explicit core marks, literal colour descriptions and exact nominal area. Unspecified values remain blank; installation lengths and manufacturer assignments are not inferred. The two free terminals remain visible through validation/terminal reports even though a wire list has one conductor row.

Prepare a report at the captured project revision and collect a destination through the native/browser adapter. Recheck the original session/revision after the asynchronous chooser and immediately before writing current-value output. If it changed, retain the project and request an explicit refresh; do not silently export a different active project or label stale data as current. Destination cancellation/failure changes neither authoritative data nor history. Export bytes remain generated output outside the project document.

The bounded controller/conveyor hierarchy overview/detail integration is now implemented ([ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md)). Printable/issued drawings, BOM, manufacturer assignment and Git UI remain required later by the original scope, not included implicitly in the first CSV acceptance.

## Remaining acceptance work

The [roadmap](roadmap.md#ordered-work) owns delivery order. The CSV destination/writer contract above is delivered ([ADR 0086](decisions/0086-revision-checked-wire-list-export.md)); explicit conductor-first routing, navigable draft diagnostics and the saved-project/report acceptance example are implemented ([ADR 0087](decisions/0087-project-diagnostics-and-conductor-first-routing.md)). Interior vertex movement is implemented ([ADR 0092](decisions/0092-interior-route-vertex-handles.md)); explicit endpoint review is implemented ([ADR 0093](decisions/0093-reviewed-conductor-termination-changes.md)); reviewed existing-core cable assignment/transfers are implemented ([ADR 0094](decisions/0094-reviewed-cable-core-assignment.md)); reviewed spare-core creation is implemented ([ADR 0095](decisions/0095-reviewed-spare-core-creation.md)); the [electrical-field and numbering contract](electrical-fields-and-numbering.md) now defines project occurrence numbers, physical ownership, exact units and report compatibility. Manual numbering and physical fields/core marks are implemented; reviewed batch numbering is also implemented; richer topology remains scoped under R3.

Regression coverage must preserve failed/cancelled New, exact placement/mapping IDs, no import/history on cancellation, existing-conductor review, invalid destination rejection, attached endpoint preservation during segment edits and drawing-only deletion. Export coverage must include stale choosers, failed writes, Unicode/quoted labels, unconnected drafts and unchanged project/history after output.

For implementation use the [local gates](testing-strategy.md#local-check-profiles), real temporary files and available-host smoke. The [checklist](implementation-checklist.md#recorded-verification) records current evidence; browser interactions do not establish native chooser or Windows/Linux acceptance.

The project-wide Cables and cores review groups existing conductor identities under explicit ordered device/subsystem endpoints. It never rewires them or changes any view geometry. Source transfers require per-core approval and retain empty source groups. New/edit/remove grouping, no-op redo preservation, pinned restrictions and exact undo use the existing command/persistence contracts; the additive New spare cores count creates real free-ended conductors with retained preview IDs and exact creation undo; manual project wire numbers are independent occurrence parameters, while physical core marks remain source-owned and cable type/capacity remains separate. Transfer previews validate cable-local core-mark uniqueness without renaming any conductor.

## Proposed global labels and named nets

A global label places a project-wide named net on a schematic. For example, place **PUMP_ENABLE** at a controller output on drawing 101, then place independently created **PUMP_ENABLE** labels at two drive inputs on drawing 204. All three belong to one logical net. One label is valid on its own, and any number may share a net on the same sheet or across documents in the project.

### Electrical pane as the entry point

Keep **Global labels** visible as a top-level branch in the Electrical explorer, including in an empty project. Its hierarchy is **Global labels → net → sheet → label placement**. For example, expand **PUMP_ENABLE**, then **204 · Drive controls**, to find two separate input placements at **Drive 1 · Enable** and **Drive 2 · Enable**. Include unattached placements under their sheet, and retain named nets with no placements. A shared view can expose multiple paper destinations for one placement; count the placement once.

- From **Global labels**, choose **New global label…** to start placement and create or select a net. From a net, choose **Place label on this net** with the name already filled in. If there is no current schematic destination, choose the sheet first. Escape discards the unplaced draft.
- Selecting a net shows its shared name and members. Selecting a placement shows its direction, attachment and appearance. Activate a placement to open the sheet and highlight the tag. **Find in electrical tree** on a canvas label expands the same path. Use the existing action dispatcher for tree, ribbon and search entry points.

### Preferences and object defaults

Extend the existing searchable Preferences window. Make **File → Preferences…** its primary menu entry and add a labelled settings cog at the top right beside command search. Both open the same window. Keep **Drawing defaults and styles** as the project-specific editor for settings already copied into a drawing. Keep existing appearance, layout and units pages and migrate their saved settings in place only if necessary.

Inside **Object defaults**, use a category tree on the left and the applicable inspector controls and preview on the right. Show the values a normal newly placed object will receive. Reuse the ordinary inspector's property definitions, controls, units and validation. Omit instance-only properties such as identity, net assignment, coordinates and attached terminals.

| Category | Example editable defaults |
| --- | --- |
| Captions | Font family, text height, bold, italic, colour and alignment |
| Global labels | Font, text height, tag padding, outline, fill, reference format and initial direction |
| Wires | Normal wire appearance and initial physical fields supported by the wire inspector, with child rows for user-defined wire classes |
| Cables | Overview stroke, colour, caption appearance and applicable creation defaults; library construction and actual core terminations keep their existing owners |

**Wires → Normal** supplies the baseline. **New wire class…** creates a named child such as **24 V DC** or **Video** with sparse overrides. Fields show their inherited value and support **Use default** individually. A compact class selector in the wire tool starts at Normal or the user's chosen default class. Store class identity separately from its editable name. A net can contain wires of different classes, and selecting a class never assigns a net. On removal of an in-use class, offer a reviewed reassignment with exact undo.

**Persistence and effect of edits.** Preferences owns the user baseline above projects. Apply persists it on this machine across restarts. Each new project receives an independent copy as its initial state. Once created, project-specific adjustments participate in project undo and Save. This lets shared drawings reopen consistently on another workstation while retaining the author's preferred starting values. Seed older projects from their existing drawing defaults and creation presets; merely opening Preferences makes no edit.

Keep linked appearance, initial values and local overrides distinguishable in the inspector. Changing an inherited font or stroke refreshes instances that still inherit that property, following the existing drawing-style precedence. Physical values such as wire colour or cross-section and initial label direction are creation values copied onto new objects. Changing a preset must preserve the recorded physical specification of existing wires. **Apply** validates the active scope and reports where it was saved; invalid values keep the draft open. **Cancel** discards unapplied changes. Project changes still use the normal save/close prompt.

### Create, reuse and edit

- Start **Global label** on blank paper or from a wire. A compact placement bar offers a searchable **Net** field and **Direction**. Enter a new name to create the net, or pick an existing net from the project list. Confirming an exact existing name reuses it. The preview shows the attachment tip and highlights the wire that will receive it. The first committed placement creates the new net and label in one undo step. Escape before placement discards the preview.
- Place freely and draw a wire to the tip later, or snap the tip to an eligible wire end or span. An unattached tag already belongs to its named net and appears in search. Its attachment grip indicates that it has no local wire. At a crossing, highlight and select the intended wire explicitly.
- In Properties, **Assign to net** moves this placement to an existing or newly named net. **Rename net** changes the shared name wherever it appears. Show how many labels use the name before renaming. Proposed naming rule: trim surrounding whitespace, preserve case, and offer close matches in the picker. Renaming to an existing name should direct the user to reassignment or an explicit net merge.
- Clicking a destination reference jumps directly when there is one other placement. With several, open a compact list showing drawing number, sheet title, direction and attached object. Include same-sheet destinations and highlight the exact label on arrival. Derive references from current drawings so renumbering a sheet updates all references. A shared view printed on two sheets gives two navigation destinations for the same placement.
- Removing a placement removes its attachment and leaves the other placements valid. Retain an unused net in the picker so it can be reused or explicitly deleted. Undoing the initial creation restores the original project, including its net list.

### Electrical model and cable handling

Give each net a stable project identity and a unique name. Each placement stores its own identity, net reference, view, attachment or free position, orientation, direction and appearance overrides. Derive the net's member list from those references. The logical net view can then show all attached runs, terminals and floating labels. Physical continuity traces, wire lists and cable schedules continue to describe the actual conductors, their terminations and core membership. A logical net can span several physical wires.

Multiple placements on one wire can identify the same net. If placing or reassigning a label would name that wire with two different nets, show the conflict and require an explicit resolution. Moving or deleting one of several same-net labels on a wire must preserve membership supplied by the others.

Attach a signal label to an individual cable core just like a wire. For a multicore cable overview, offer **Cable reference** to navigate the whole cable, or **Core net** to select a core and assign its signal. A cable reference can share the tag appearance and destination-list interaction while retaining cable identity and each core's independent net. A drawing-only gap in a long run can later place two tags on the same net and preserve the underlying route for restoration.

### Direction and appearance

**Input**, **Output** and **Bidirectional** describe the signal at each placement. A controller can show Output and both drives can show Input on the same net. Give each direction a distinct KiCad-style outlined silhouette with a clear attachment point. Rotation or mirroring changes which way the tag faces on paper while preserving its direction property. Direction can support future rule checks. Multiple inputs, outputs or bidirectional placements are valid to place.

Project **Drawing defaults → Global labels** supplies the named style, font family, text height, bold and italic, text colour, tag padding and minimum height, outline colour and weight, fill and destination-reference visibility. Fit the tag to its text using the selected font. Expose the same appearance controls in the selected label's inspector with a preview and **Use default** per property. Inherited values follow later default changes. An explicit override affects only that placement. Check the tag shapes and text at print scale, in monochrome and on all paper themes. The visual reference is the [KiCad Schematic Editor](https://docs.kicad.org/10.0/en/eeschema/eeschema.html).

### Delivery and acceptance

1. **Named nets, membership and explorer.** Deliver the Global labels branch with create, place, inspect and reveal actions against real net and placement identities. Add versioned project records, validated create/reuse/reassign/rename commands and undo/redo. Open older projects with an empty net list. Test one label, many labels, name collisions, conflicting wire assignments and deletion of the last label.
2. **Placement and properties.** Ship the compact placer, free and snapped tips, all three directions, project appearance defaults and per-label overrides. Verify that connecting a wire to a free tag, moving a tag, rotating it and cancelling a draft each produce the intended electrical and drawing state.
3. **Object defaults and wire classes.** Bring the existing project drawing controls into Preferences first, then add category inspectors, Normal and named wire classes, and persisted user defaults inherited at project creation. Test restart, new project, save/reopen on a fresh workspace, inheritance, local overrides, project undo and legacy migration.
4. **Navigation and cable workflows.** Exercise one output and two inputs across two sheets, including two on the same sheet. Follow each reference, rename and renumber, then save and reopen. Verify independent core nets and whole-cable references. Compare logical membership and physical reports before and after the edits.
5. **Drawing lifecycle.** Test shared-view duplication, clipboard paste within the project, rerouting and exact undo. A pasted placement retains its net and gets its own identity. Removing an attached drawing run must surface the resulting unattached labels. Add the optional displayed gap after membership and attachment semantics are working.
