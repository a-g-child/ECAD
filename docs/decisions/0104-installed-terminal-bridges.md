# 0104 Installed terminal bridges

Date: 2026-11-19

Status: implemented; verification and platform limits are recorded in the [capability checklist](../implementation-checklist.md#recorded-verification).

## Installed relations and ownership

A terminal bridge joins at least two distinct real terminals in one common immediate subsystem, or the project root. Each has a project-wide typed TerminalBridgeId, explicit scope and canonical terminal membership. Duplicate input references, missing terminals and crossing scope boundaries reject. Redundant overlapping bridges remain independent installed relations; removing one preserves continuity through the others.

Bridge edits create no conductors, numbers, cores, anchors, routes or glyphs. Continuity traverses bridge membership explicitly while physical reports retain actual conductor A/B attachments. Terminal CSV connection states continue to describe wire attachments, not all reachable continuity. A separate terminal-bridges.csv captures one row per actual bridge member with real device and terminal identities. Current-value export rejects stale report revisions; historical encoding remains explicit.

Reusable bodies own their included bridges. Complete instance maps remap both bridge and terminal identities, preserve surviving IDs on adoption and isolate different occurrences. Pinned bridge bodies require Make local or adoption. Project-owned bridges may reference exposed pinned terminals, including within their immediate scope; this does not make their bridge source-owned or allow private terminal access. Adoption and rebinding revalidate these references. Losing exposure, removing referenced terminals or moving devices to a different immediate scope rejects atomically. Make local retains ancestry and rollback/undo restore exact instance state.

## Captured desktop review

The unbound project.terminal_bridges.edit action is available through Edit → Terminal bridges…, command search and the shared keyboard dispatcher. One review captures the original session revision, installed bridge catalogue, terminals/exposure, scopes and a reserved new identity. Users explicitly choose new/existing membership or removal. Preview retains a validated closed insert, replace or remove proposal; Apply commits it as one history transaction. Equal replacements preserve redo and checkpoints.

Invalid matching previews clear older proposals before parsing; foreign review requests cannot invalidate the retained review. Replaced/cancelled tokens, stale/equal-content undo contexts and replayed input IDs reject. Pending reviews participate in native dirty/revision keys, save-as and tool guards. Editing a control invalidates client Apply; text/IME and asynchronous replies remain scoped to the review. Source-owned bodies are visible read-only. No drawing representation or placement is added in this slice.

Reports → Export terminal bridges CSV uses the existing revision-checked chooser/download lifecycle and an explicit captured format. Existing wire and device exports retain their formats.

## Capability storage and maintenance

Project v25, electrical body v7 and subsystem library v5 carry bridge bodies and complete occurrence mappings. Older envelopes reject these capabilities, including explicit empty fields; null, malformed IDs and duplicate/missing mappings reject. Content without bridges retains its prior canonical capability envelope. Nested symbol schemas remain independently checked and immutable published bodies remain unchanged.

Before adding this transport/review family, the ADR 0103 review triggers were addressed: snapshot/scene rows moved into snapshot_rows.rs and shared pending-review lifecycle keys/guards into review_lifecycle.rs. The controller is now 741 lines and central envelope DTOs 787 lines; keep feature business logic in its own modules. Review another cohesive extraction before either exceeds 800 lines. The browser registration entrypoint retains the ADR 0103 exception: extract process helpers before a new backend lifecycle mode or second host.

Next topology work is cable pairs and screen/bond structure under the existing contract. Interface-crossing bridges, terminal capacity/ratings, bridge artwork and manufacturer parts need explicit later contracts.
