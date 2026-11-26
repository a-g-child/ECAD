# 0069 — First electrical authoring workflow

Status: accepted design direction; the initial New project lifecycle and headless symbol/mapping/command/persistence foundation are implemented. Visible symbol/device placement and connection/export work remain pending; verification is recorded in the implementation checklist.

## Context

The core already distinguishes electrical devices/terminals/conductors, view-local terminal anchors and graphical routes. The desktop can edit fixture content, sheets and templates but cannot yet construct the original electrical milestone from an empty project. Shared editor infrastructure must not blur electrical creation with drawing primitives.

## Decision

Use the [electrical authoring plan](../electrical-authoring-plan.md) as the implementation/acceptance contract for one project, two generic two-terminal devices, one conductor and its route, live property projection, exact history/save/reopen and desktop CSV export.

Place device commits the electrical occurrence, terminals, symbol representation and owned anchors as one transaction. A second representation explicitly references an existing device and does not add equipment. A minimal saved project-bundled symbol definition supplies stable local pin identities and drawing content, with explicit mappings to actual terminals. New representation placement starts with translation only; anchor positions must agree with checked origin/local-pin geometry. Movement owns the complete representation/anchor/touching-route edit and exact inverse.

Connect terminals creates a conductor and its complete route together only at successful finish. Route existing retains `drawing.route.create`'s existing geometry-only semantics and W binding. The new connection action starts unbound, available through the shared registry/ribbon/palette. A later shortcut change requires a deliberate compatibility decision. Crossings, snapping and drawn shapes never create connectivity. First interactive creation requires two different attached terminals; existing free ends and self-loops remain valid documents.

Retain one authoritative Rust project and the existing commands, revision-bound closed previews, protected input, monotonic dispatch and separate DTO/storage contracts. Import saved symbol bodies as part of the project placement transaction, without mutating shared libraries. Reuse common text, appearance, primitive, preview and coordinate adapters. Do not repurpose template or subsystem revision storage as a symbol definition schema.

New project creates an unsaved session with one saved-template-backed schematic sheet after lifecycle guards. The initial sheet/view is the new baseline, not undo in the old project. New/Open/Close and native chooser failures preserve existing sessions. CSV export uses the current report encoder with captured target/revision and freshness checks after the chooser.

## Boundaries and follow-up

This intermediate workflow does not complete the original controller/conveyor, manufacturer-part or Git acceptance. General net/junction/splice/shield semantics, custom symbol authoring, multi-part mappings, arbitrary representation transforms, reconnect review across views, multiple projects, parts, hierarchy navigation and issued outputs remain separate extensions. Existing core validation must reject unsupported edits rather than infer mappings or drop routes.

A full generic device-definition catalogue is not required for the first plain Device plus saved two-pin symbol. Revisit that boundary when reusable terminal roles/engineering attributes or manufacturer compatibility require a real device-definition model. Revisit the two-pin/translation-only restrictions when another concrete symbol or connector workflow is implemented. Agree on mappings and persistence before broadening authoring UI.

The complete electrical workflow requires the plan's model, failure/history, bridge, browser, file export and explicitly recorded native acceptance gates. Implemented New project uses a pure application baseline builder, the existing adapter's saved-template bundling policy, a registry/dispatcher review/confirmation pair and a fresh unsaved document session. Confirmation validates its original revision and never reuses the previous project's undo history. No new persistence format is needed for this baseline; the remaining symbol/representation records will require their own schema work.
