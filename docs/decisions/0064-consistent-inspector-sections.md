# 0064 — Consistent inspector sections and shared field input policy

Status: implemented layout/input-policy slice; verification is recorded in the implementation checklist.

## Decision

Focused sheet and template-artwork inspectors use the shared `PropertySections` control and applicable Content, Appearance, Geometry and Object groups. Sheet graphical text belongs to Content; text/stroke/style attributes belong to Appearance; origins, vertices and route geometry mode belong to Geometry; electrical identity, names and references remain Object properties. These are UI categories over existing typed registry rows, not persisted property bags or new editing permissions.

Cell text uses Content and Appearance with its specialised Layout section retained. Caption/content remain two channels of the same font controls. Standalone text has one content field. Picture content, fit and placement use the same grouping through `PictureFields`; sheet picture actions share the Object group containing existing identity/reference rows. Hidden or inapplicable groups are omitted.

`SheetProperties` owns sheet inspector rendering and section state, separate from report rendering. Selected template artwork supplies the same groups rather than nesting an unrelated artwork form. The numeric artwork catalog retains its explicitly staged management workflow. Shared text, appearance, picture and dimension controls retain their existing adapters and exact values.

## Field and state ownership

`PropertyCompletion` owns composition tracking, Enter/Ctrl-or-Cmd+Enter, Escape/revert, choice completion and focus recovery for sheet rows and font controls as well as existing template/picture controls. Failure returns focus to the original field rather than the next field. A retained focus root resolves controls after a successful rebuild or revert.

Owner policy remains explicit: sheet text/numeric fields use Enter/Apply, accepted choices apply, and successful sheet commands return focus to the canvas. Merely collapsing a pane does not publish staged sheet input. Template contextual fields retain Tab/blur completion and original-target validation; the catalog retains Apply/Revert. Multiline Enter and native text/IME undo stay local to text input. Equal-valued explicit edits still count as intentional proposals; pending state is not inferred solely from comparing displayed values.

Sheet edit callbacks now retain the complete context projected into the form, including original selection and revision. Completion cannot silently re-query a new selection. Existing application validation, batch appearance edits, inheritance/reset and exact undo remain authoritative. Invalid values remain visible after validation failure; stale commands retain the existing resynchronisation/error policy.

Expanded sections belong to the editor's transient workspace state, survive edits/tab changes and remain independent between sheet/template inspectors. Scroll is retained for the same inspected context and resets for a different selection/sheet/session; template cells retain their existing context-aware scroll policy. Properties focus expands the relevant section and skips hidden picture-file controls. None of this state enters document history or persistence.

## Follow-up boundary

This slice shares field mechanics and presentation. Automatic completion of pending sheet fields before selection/tab changes is now implemented by [decision 0065](0065-captured-sheet-inspector-proposals.md), completing the transaction follow-up from this slice. It requires an atomic captured sheet proposal and pending-input lifecycle protection; do not approximate it with several independent field commits or blur-triggered re-querying. Existing native lifecycle guards are unchanged. Revisit common timing only with failure, delayed-target, IME and undo coverage across editors.

## Verification

Browser workflows cover applicable group ordering, read-only identity, section retention through edit/undo/tab changes, exact pending text through pane collapse, narrow layout/scroll retention, sheet IME input and invalid-field recovery, and selected template text completion/revert. Existing mixed/inherited font edits, caption/content formatting, pictures, contextual selection, delayed proposals and histories remain required. Browser automation and native host builds do not establish native Windows/Linux interaction parity.
