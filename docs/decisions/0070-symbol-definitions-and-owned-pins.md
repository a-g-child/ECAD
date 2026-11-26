# 0070 — Saved symbol definitions and owned terminal anchors

Status: implemented headless foundation. Placement/rendering/inspector UI remains the next slice of the [electrical authoring plan](../electrical-authoring-plan.md).

## Decision

`SymbolRef` identifies an immutable definition/revision independently of a real device. `SymbolRevision` holds a literal name, whole local stroke paths and stable local pin identities/labels/positions in integer micrometres. It contains no project terminal/device IDs. A generic two-pin block is built with the shared checked line/rectangle geometry; symbol strokes and graphical polylines share path validation. Arbitrary text artwork, curves, custom symbol editing and library publication are not added by this foundation.

`SymbolRepresentation` pins a bundled body and references one existing device and drawing view, a translation-only origin, explicit local-pin → real-terminal/owned-anchor mappings and separate ordinary stroke/text appearances. Text appearance uses the existing shared attributes; live designation/terminal text is not copied into the saved definition. Repeated representations of one device do not add equipment or electrical connections.

The first mapping contract is a complete bijection: every local pin maps to one distinct terminal of the represented device and one distinct placed anchor, covering the device's full terminal set. Duplicate/missing pins, foreign terminals, reused anchors, missing bodies/views, invalid style roles and coordinate overflow reject before mutation. Do not infer mappings from labels or coincident positions. Multi-part/subset mappings and zero-pin symbols need a later explicit extension.

The representation origin plus local pin positions determine the materialized `TerminalAnchor` positions. The project maintains a derived anchor-to-representation ownership index. Generic anchor movement, transform, removal and restoration reject owned pins; wholesale drawing replacement also validates every existing symbol mapping. Removing a representation is blocked while routes touch its pins; a successful removal retains the electrical device/terminals. Referenced styles and saved bodies cannot be removed while representations use them.

Group translation uses the existing simultaneous anchor/route geometry engine, visiting the deduplicated union of touching routes. `SymbolLayout` retains complete affected representations, anchors and route vertices. Restoration cannot rebind terminals, change styles or omit affected geometry. Symbol commands keep localized inverses; they do not use full-project snapshots or reverse movement for history. Equal body imports and unchanged movement preserve redo/checkpoints, while failed placement batches roll back newly imported bodies/devices exactly.

## Persistence and boundaries

Project v17 adds an optional strict symbol bundle with its own v1 record contract, containing complete immutable revisions and representation mappings. Existing anchor records remain in drawing data as checked projections; loading validates their exact coordinates/identities and rebuilds ownership rather than allocating replacements. Duplicate revision/representation/mapping records and unsupported headers/fields fail visibly. Saved bodies are sufficient offline; no library path enters the project.

The writer selects v17 only when symbol bodies or representations exist. Projects without them retain their previous feature-appropriate v13–v16 format and canonical fields. Legacy anchors/routes remain standalone; loading does not invent devices, symbols or pin bindings. Equal-valued explicit text overrides remain explicit. Strict older project versions reject symbol payloads rather than dropping them.

Symbol storage is distinct from templates and reusable electrical subsystem bodies. The latter continue rejecting drawing-bearing content, including unplaced symbol definitions. Existing pinned-instance ownership/adoption guards remain authoritative. This change does not add a global symbol publisher, definition editor, generic device library or manufacturer schema.

## Verification and extension

Adapter/application regressions cover immutable body conflicts, invalid mappings, complete placement rollback/undo, repeated representation counts, owned-pin guard bypass attempts, common-offset and external-route movement, exact restoration, no-op/overflow behavior, strict malformed persistence, offline reopen/report counts, explicit text overrides and legacy canonical preservation. Full/core, existing browser and native-host gates protect regression compatibility; those browser tests do not establish symbol placement/rendering or native symbol interaction.

The next slice adds actual registry actions, captured bridge projections/targets, live body/pin rendering, shared inspector controls and pointer/numeric placement. Mixed symbol/standalone-anchor group layouts must be moved simultaneously through one coherent geometry operation; do not sequentially move both ends of the same route through separate tool adapters. Revisit the complete-device/translation-only body contract when a concrete multi-part, custom symbol, connector or transform workflow requires it.
