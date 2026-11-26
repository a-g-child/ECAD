# 0153: Direct undoable edits and explicit precision

Status: implemented, 2026-11-23. Supersedes the routine confirmation requirements in ADRs 0139, 0140, 0146, 0150 and 0152; their model, ownership, revision and exact-history rules remain intact.

## Decision

An explicit command or completed pointer gesture is sufficient consent for a deterministic project edit that one Undo restores. Do not ask the user to approve the same instruction again. Keep core validation, closed captured proposals, the shared dispatcher/input stream and exact undo; removing a confirmation does not bypass any of them. Report numbering, cable and other-view consequences after success. Never auto-accept an ambiguous electrical target or source/contact mapping.

Ordinary object drags and wire segment/vertex drags keep their ghost and snap feedback but hide the numeric panel throughout asynchronous initialization, preview and release. Release drains the last pointer intent and commits once. Invalid releases cancel without leaving an invisible tool active. Escape cancels; obsolete initialization/replies cannot revive the drag. Right-click a draggable object or selected group and choose **Move precisely…** for the existing retained reference/absolute-coordinate tool. M, ribbon, Edit and command search retain the same registered Move action. This explicit panel stays open until Apply, a positioning click, or Cancel; mouse release alone does not dismiss it.

Clicking an eligible wire end/section captures the exact target, validates that click and commits without a second Finish. Hover remains transient and cannot commit. Pending hover cannot retarget the captured connection. Real pin clicks keep their existing completion behavior. Floating drafts still need Enter/double-click to say where routing ends; ambiguous existing/new-conductor selection remains an input choice with an Apply/Finish action. Colours, pulses, real junctions, compatible identity preservation and rejected joins remain unchanged.

Delete on a selected wire section consumes the closed cut directly. The existing bridge acknowledgement flag now represents the explicit Delete instruction, not a separate checkbox. Invalid cuts do not mutate; failed commits expose an error/retry/cancel panel. Cable/core, number and other-view consequences appear in the result message and one Undo restores the entire prior state. Deleting artwork versus electrical section cutting remain distinct captured targets.

Make local and Forget ancestry consume their core-captured occurrence token inside the already-held workspace operation lock. There is no confirmation dialog or delayed UI callback. Failure releases only that token and propagates the original error. These edits still preserve exact rollback/history and indexed ownership; publication remains outside project undo.

Applying an explicitly requested table layout includes surplus cell removal. Keep the explanatory removal count, remove the checkbox, and let the existing template history restore cell IDs, contents, bounds and styles.

## Review of remaining surfaces

| Surface | Disposition and reason |
| --- | --- |
| Drag coordinates, clicked joins, section cuts, ownership changes, surplus table cells | Confirmation culled in this delivery. |
| Text/symbol/picture insertion, exact move/rotate/mirror/align/distribute, grid/preferences/metadata/table fields | Keep controls that collect actual content, coordinates or settings. Apply completes the input; it is not an additional approval dialog. Precision is explicitly invoked, never shown by dragging. |
| Multiple existing conductors, Select other, destination sheets, pin bindings, terminal/cable mappings, per-view endpoint resolution | Keep real choices. Never infer connectivity, spare intent or mappings merely because Undo exists. |
| Numbering; junction/terminal-bridge authoring; cable structure and part mappings; explicit Collapse section | Delivered in [ADR 0154](0154-automatic-form-previews-and-single-apply.md): changed fields validate automatically and one Apply drains/consumes the latest closed proposal; Remove bridge and Collapse section execute directly. Keep evidence visible and errors actionable. Requires preserving each retained draft's composition, dirty-field, stale-token and map completeness rules; do not simply enable Apply on an old token. |
| Subsystem/symbol/template revision adoption | Keep choosing revision/mappings and comparison evidence. Automatic preview is delivered for subsystem/template adoption in ADR 0154; symbol adoption already previews automatically. No separate confirmation-only screen follows Apply. |
| Library publication, external exports, save conflicts, unsaved close/quit/reload | Retain lifecycle/external-effect decisions: project Undo does not reverse these operations. |
| Accept unverified manufacturer declarations | Keep the explicit modeling choice: it changes the recorded verification policy, rather than confirming an ordinary edit. |

This audit covers sheet tools, editor/template controls, ownership, preferences, navigation, saved revisions and external lifecycle surfaces. The automatic-preview candidates listed here are delivered in ADR 0154; necessary input, mapping and external lifecycle decisions remain.

## Verification and revisit conditions

Isolated controllers cover hidden drag controls, invalid-release cancellation, exact final-preview draining, pointer/click queue races, hover-only non-commit, direct closed cut consumption, stale responses, failure retry/cancel and ownership-token cleanup. Real Rust-backed browser workflows cover right-click Move precisely with a retained group, direct end/section joins, junction reuse, direct section deletion, table shrink and local/ancestry edits with exact undo/redo. The normal UI, desktop and Rust gates are recorded in the implementation checklist.

No persistence schema, public action IDs or electrical mutation algorithms change. Movement still owns one preview pump; explicit precision and pointer drag are presentation variants, not separate command implementations. Split the move/wire controllers only when another independent interaction mode is added, retaining their single intent/commit owner. Broader latency profiling and native physical interaction acceptance remain separate from this confirmation audit.
