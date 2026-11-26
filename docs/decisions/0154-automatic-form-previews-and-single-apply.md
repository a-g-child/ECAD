# 0154: Automatic form previews and one Apply

Status: implemented, 2026-11-23. Completes the automatic-preview follow-up from [ADR 0153](0153-direct-undoable-edits-and-explicit-precision.md). Supersedes the manual Preview-button requirement in the affected authoring/revision decisions; their captured proposal, validation, electrical ownership and undo rules remain intact.

## Decision

Remove the mandatory Preview button from wire numbering, junction/splice creation, installed terminal bridges, cable grouping/spares/construction, device and cable manufacturer mappings, subsystem revision adoption and template revision adoption. Validate changed fields automatically and keep the actual before/after evidence visible. Symbol revision adoption already previews automatically and retains its existing flow.

One Apply accepts the current form. It may be pressed while automatic validation is pending: freeze fields, drain the latest preview, and commit only its valid closed token. If validation fails, keep the form and raw input intact, expose the error, and do not edit the project. A known invalid idle form disables Apply; composition always protects Apply/Cancel. Ctrl/Cmd+Enter in part/subsystem forms means Apply, without first requiring a Preview shortcut. No new global shortcut listener or action ID is introduced.

Use a small AutomaticPreview adapter over the existing serial PreviewQueue. Each edit invalidates the old token synchronously. Its version predicate is checked after every awaited dependency/request before updating tokens or evidence. Only the latest queued state may be accepted; earlier failures cannot overwrite newer input. Controls remain editable during preview, and aria-busy identifies unfinished comparison evidence without replacing the form. Cancellation/composition/replacement invalidate pending callbacks; cancellation drains issued work before releasing its original review. No speculative cache or general form framework is added.

Manufacturer and subsystem raw drafts remain distinct from complete validated proposals. Capture their review ID in each queued draft request rather than reading a later form's review when a request runs. Automatic full previews wait for raw-draft draining and recheck lifetime before sending or accepting. Incomplete mappings, invalid exact values and retained drafts stay editable. Restoring a valid retained draft now validates it automatically; restoring invalid data never manufactures a usable token.

Cable grouping and construction remain separate explicit edit modes within one cable review. The first edited group locks the other mode and cable switching until Apply/Cancel, preserving existing transfer, source-owned structure and pair/screen/bond rules. Auto-preview never checks transfer, route removal, unverified-declaration or mapping choices for the user.

**Remove bridge** directly prepares and commits the explicit removal command. It invalidates/drains membership previews first, so an earlier queued upsert cannot win. **Collapse section** likewise drains its captured connected-collapse proposal and commits once; it remains distinct from Delete section's real electrical break. Both support exact undo and retain failure feedback without another confirmation.

Template comparison refreshes when selected sheets/documents, variants or field mappings change. No sheets selected means guidance, not an automatic adoption. Missing variants and required/typed field mappings remain explicit choices. Publication, exports, save conflicts and unsaved close/quit decisions remain unchanged because project Undo cannot reverse their external effects.

## Verification and limits

The actual numbering controller is tested with delayed previews, rapid replacement values beyond JavaScript's safe integer range, Apply during validation, duplicate clicks, invalid-input recovery, composition, cancellation and replaced-form failures. A real Rust-backed delayed-preview browser case verifies that one Apply commits only the final literal numbering options and one Undo restores the original values. Existing browser workflows now wait for automatic evidence rather than clicking a removed Preview button; they retain topology, mappings, hidden-view choices, raw draft restoration, compatibility findings, IME, publication boundaries, save/reopen and exact history assertions.

No authoritative model, persistence schema, public action IDs or bridge operation types change. Automatic preview remains transient; only the existing validated commit writes history. Full Rust/UI/desktop gates and a native build are recorded in the implementation checklist. Browser automation does not establish physical native interaction or Linux/Windows runtime acceptance. Revisit validation scheduling if profiling shows typing latency on large captured reviews; no performance capacity claim is made here.
