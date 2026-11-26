# 0106 Hierarchy overview/detail integration

Date: 2026-11-19

Status: implemented through the headless core and bounded desktop; actual verification and platform limits belong in the [capability checklist](../implementation-checklist.md#recorded-verification).

## Sheet-owned drawings over real occurrences

HierarchyDrawing is a project-owned drawing record keyed by SheetId, stored in DrawingDocument independently of electrical containment. It has an explicit functional focus (project root or one SubsystemId), exact node origins, cable overview bends, subsystem detail destinations and interface continuation markers. Its positions use the coordinate system of the sheet's placed view; ordinary source-view geometry remains separate. Several sheets can focus on the same occurrence without copying its equipment.

A node is a typed real DeviceId or SubsystemId, represented once per hierarchy sheet. Devices must belong to the focus's immediate scope and subsystem blocks must be immediate children. Complete representation identity includes the owning sheet and typed occurrence identity. A cable overview is keyed by the real CableId; its ordered endpoint positions derive from the real cable's A/B device/subsystem nodes. Its explicit interior bends are independent of conductor routes. Node origins, bends and markers retain integer micrometres; fixed node/marker extents and endpoint offsets use checked arithmetic. Bridge review values are strings; scene millimetres are display-only floats.

Node/interface labels, cable designations, real core ends, wire numbers and pair/screen/bond counts are live projections. Geometry and cable grouping create no terminal or conductor. Interface glyphs represent existing exposure; they are not invented route anchors. Source-view wire geometry and electrical core attachments retain their existing identities and editing contracts.

## Explicit destinations and return navigation

A subsystem detail link names an exact destination sheet focused on that occurrence. A continuation's complete identity is (source sheet, source InterfacePortId); it names a destination sheet and interface. Both interfaces must be represented there and expose the same real TerminalId. A different occurrence of the same reusable definition cannot satisfy this rule by equal local IDs or labels. Cross-sheet continuation cycles are legitimate navigation; they do not introduce containment cycles or conductive edges.

Clickable subsystem blocks and continuation markers follow these stored references. Cable inspection lists actual A/B terminal assignments and every applicable real route placement. Users choose the exact destination when several sheets/views represent a core; the host never selects the first match. Following a core validates its cable membership, destination sheet/view and RouteId before opening/selecting it. Selection is restored after sheet activation so the source sheet cannot consume a destination route selection.

Navigation uses captured revision/sheet context, the existing workspace.editor.activate registry/dispatcher path and shared monotonic input IDs. hierarchy.back is a separately registered unbound document action. Its bounded 64-entry return trail is transient workspace state, matches the current destination sheet and clears on project replacement. Navigation does not change project history, dirty state or physical data. Per-sheet selection/cameras use the existing workspace owner. Missing/stale/replayed requests and active tool/inspector/editor drafts reject before navigation.

## Authoring and atomic model changes

The unbound project.hierarchy.edit action opens Edit → Hierarchy overview and detail…. One retained review captures its original context and fresh subsystem/interface identities. It supports creating a nested local subsystem, moving a local device, exposing/removing a real interface, replacing a hierarchy sheet layout, and removing a layout. Diagram placement uses exact numeric origins; existing source-view geometry does not move with electrical containment.

Configure the destination sheet's functional focus before adding its detail link. Layout controls choose real immediate occurrences, existing cables, explicit detail destinations and interface continuations. A whole addressed-sheet map can be replaced atomically in the headless API when linked sheets must change together. The bounded desktop edits one layout per review; incoming links must be resolved explicitly before changing their destination focus.

A closed HierarchyPreview validates the candidate before commit and retains exact commands. Committed layout inverses retain only addressed old layouts. Invalid matching previews revoke old proposals before parsing; foreign reviews cannot invalidate them. No-ops preserve revision/redo/checkpoints, late failures restore exact state, and Cancel/IME/edited-preview protections follow the existing review lifecycle. Pending reviews participate in native dirty/revision keys, save-as and editor/tool guards. Changing a draft's operation or sheet is locked after editing.

Referenced sheet, occurrence, interface and cable deletion rejects until its layout/link references are resolved. Reparenting, device movement and source adoption validate resulting scope/reference consistency. Pinned electrical bodies remain read-only; their hierarchy representations are project-owned. Make local and explicit adoption retain normal source ancestry and stable mapped occurrence identities.

Cable grouping review now uses ReplaceCables for complete addressed source/target bodies. This validates one atomic candidate and retains exact old bodies/index state. Temporary remove/reinsert operations must not break a valid overview reference to a surviving cable. Grouping transfers still require explicit approval, preserve source identities and construction, and never rewire conductors. Removing a represented cable grouping requires removing its overview first. A genuine cable-end change requires its new actual endpoint node to be placed; retained bends are unchanged. Core-end reviews update the live overview without rewriting overview or unrelated detail geometry.

## Storage, output and bounds

Project v27 adds the optional strict hierarchy field. Older envelopes reject it even when empty; null, unknown fields, duplicate identities, dangling references, invalid focus and overflow reject. Ordering is canonical by sheet and typed occurrence identity. Content without hierarchy layouts retains its previous canonical capability envelope. Electrical body v8 and subsystem library v6 remain unchanged: reusable electrical bodies still reject drawing-bearing content. Nested symbol envelopes are independently validated through project v27. Existing physical CSV formats/counting meanings remain unchanged.

Canvas rendering, layout controls, captured transport and navigation are cohesive separate modules. Central controller/DTO files remain below their 800-line extraction triggers; review another extraction before adding a further transport family. The browser entrypoint retains its existing serial registration/lifecycle exception; this adds no backend mode.

This is a bounded R4 integration: numeric layout, fixed semantic node/interface glyphs, live cable/core inspection, explicit links and return navigation. Generic drawing selection/move/style controls for hierarchy glyphs, pointer placement/bend handles, richer interface artwork and durable navigation history remain extensions. No automatic wire routing, inferred continuity, manufacturer compatibility, print/PDF or production capacity claim is added. The next roadmap integration is live pinouts and connection labels.
