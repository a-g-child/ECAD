# 0087 — Project diagnostics and conductor-first routing

Date: 2026-11-16

## Decision

Close R1 through the existing report pane, guarded sheet navigation and shared wire gesture/preview pipeline. Register `reports.diagnostics` as an unbound document query. Preserve W / `drawing.route.create` as geometry-only; keep the Wire / `drawing.conductor.create` connection workflow distinct.

Application diagnostics derive from actual electrical terminals and conductor ends at the captured session revision. Unconnected terminals/free ends are valid draft information, independent of drawing-copy count. Invalid references and symbol mappings remain edit/load errors, never accepted as draft state. Definition-editor publication validation remains separate.

Bridge diagnostics carry typed electrical targets plus explicit sheet/anchor/route locations. Navigation validates captured revision and identity, protects pending fields/IME/tools, opens the existing guarded sheet destination, then selects/centres the location. Unplaced electrical objects remain inspectable. Any document edit, including undo/redo to equal contents, invalidates the observation and requires refresh.

Conductor-first routing retains a transient lifetime before conductor selection, protecting native lifecycle operations. Choose an exact conductor and applicable endpoint anchors. Existing same-view routes are selected with no command or history change. New routes consume a closed original-revision proposal through the registered route action; the core rejects proposals that create electrical connectivity. Reverse click order preserves conductor A/B identity. Cancellation/invalid previews preserve committed state and redo.

## Boundaries and revisit conditions

This host authoring tool supports two attached distinct terminals with placed anchors. Free-end/self-loop routing remains an explicit extension; existing valid routes can still be selected. Geometry never reconnects a conductor. Vertex handles, reconnect/disconnect review, richer electrical roles and topology remain R3. No persistence schema change or durable diagnostic cache is introduced.

Revisit navigation grouping/pagination and query costs using measured larger projects. Add mapping-error navigation if a future reviewed import/repair workspace can retain invalid candidates outside committed documents; do not weaken model validation to populate this panel.

## Evidence

Bridge acceptance starts empty, places two devices/four terminals, connects and reshapes one conductor, inspects two drafts, undoes/redoes, saves/reopens and exports the real endpoint IDs/labels. Additional cases protect wrong endpoints, superseded/cancelled proposals, conductor preservation and existing-route selection. Rust-backed Chromium workflows cover diagnostic location/stale refresh and W routing/selection/cancel/undo/redo. Gate results and platform limits belong in the capability checklist.

[ADR 0096](0096-actionable-cable-and-spare-diagnostics.md) extends diagnostics with grouped both-free conductors, empty cables, structured end counts and captured endpoint/cable review links. The original per-free-end row count is no longer the end-count API.
