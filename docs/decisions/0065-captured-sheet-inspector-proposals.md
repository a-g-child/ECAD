# 0065 — Captured sheet inspector proposals and lifecycle protection

Status: implemented; verification is recorded in the implementation checklist.

## Decision

One `SheetPropertyDraft` owns all uncommitted fields in the inspected sheet selection: literal properties, sparse font/style assignments/resets and an optional existing picture replacement/removal. Field adapters stage exact values into this proposal; they no longer commit independent font, text and picture edits. `PropertyCompletion` supplies composition, Enter/multiline Enter, Tab/blur, choice acceptance and Escape handling at the retained inspector root.

The first edit captures the original project revision, sheet, view and deduplicated target selection. It registers `InspectorPending` through the shared monotonic input stream before completion. Registration changes neither document data nor history. The bridge retains the captured context and treats the pending proposal as unsaved work for native close, quit and project replacement. Direct save-as and conflicting mutation requests reject pending input. Safe presentation/inspection requests remain available; editor action requests still reach guarded activation rather than bypassing the draft.

`EditProperties` validates the complete field patch through the existing typed property registry and `property_patch_plan`. Picture replacements use existing exact drawing carriers and validate the captured picture identity/view. The resulting commands execute in one revision-bound document batch. A failed parse, restriction, picture validation or command retains the draft, model, history and saved checkpoint. Success clears the bridge guard and returns the new projection. Equal-valued explicit overrides and sparse resets preserve their established meaning and exact undo.

The normal legacy single-property/appearance requests remain available when no inspector proposal is pending. They cannot bypass a registered draft. No persistence schema or headless property ownership changes are introduced.

## Completion and navigation

Tab/blur, accepted choices and Enter/Apply finish the complete proposal. Multiline Enter and native text/IME undo remain local. Escape explicitly reverts the whole pending inspector proposal, preserving project history/redo. Pane collapse and command search do not themselves commit fields. Text input remains mounted while the pending proposal is visible or a pane is collapsed.

Selection and editor activation complete valid input first. Invalid input remains visible with its original target; navigation does not silently drop it. A canvas click used for completion selects the destination without also starting a drag. Delayed completion commits once to its original objects, while the last canvas-selection request wins. Completion restores canvas focus where needed for subsequent action routing. Unrelated commands do not silently re-query selection or advance a stale captured revision; a command following its own successful completion advances only to that reply's exact revision.

The bridge remains the guard for any native/browser action that reaches it with unresolved input. Ribbon/menu actions that need document changes explicitly complete fields before dispatch. Native keyboard/control protection and core availability/repeat rules are retained; a mutation shortcut reaching the bridge with unresolved fields is rejected rather than silently advancing context. Registered editor-navigation requests retain their existing frontend activation adapter, which completes the proposal before switching.

Image import registers the original picture proposal before asynchronous reading/validation and prevents completion while importing. Accepted bytes and placement then join the same inspector batch. Rejected imports leave a protected, explicitly resolvable proposal rather than losing the prior picture.

## Lifecycle and recovery limits

Failed registration/transport retains local values and can retry registration. If a successful commit reply is lost, explicit revert first reads current bridge state: it resets the field view to the committed document without replaying the edit or implicitly undoing history. The bridge projects the original pending context for recovery if the frontend reloads. Raw field text is session-local and is not persisted or recovered after frontend reload; the UI restores the captured selection and presents an explicit Revert pending sheet fields action. The guard remains active until that choice, rather than leaving the project permanently blocked or pretending lost text was committed. Durable recovery is a separate future workspace feature.

Successful completion precedes normal document save; a later file/save conflict therefore leaves committed edits dirty in the document controller. Native host guards continue to use the aggregate dirty contract. Nothing auto-adopts library revisions or changes electrical topology from graphical coincidence.

## Verification

Bridge regressions cover native dirty/open/save-as guards, direct mutation/activation rejection, invalid atomic batches, wrong/stale selections, read-only fields, reset restrictions, one-step undo and canonical checkpoint bytes. Browser regressions cover multi-field failure/repair before sheet activation, delayed original-target completion with last-selection semantics, no accidental movement, frontend reload recovery, explicit Save from a focused field, lost successful commit replies, mixed edits, inherited/reset formatting, IME, pane/palette retention and existing picture save/reopen workflows. Native Windows/Linux interaction remains separately unverified.
