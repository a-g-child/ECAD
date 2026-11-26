# Shared editor tabs

Implemented: one shared tab row for sheets, one retained template draft and multiple independent symbol drafts. Multiple template drafts and desktop projects remain extensions in [roadmap R8](roadmap.md#ordered-work). The user confirmed one shared row; split groups are deferred. See [ADRs 0061](decisions/0061-shared-editor-tabs.md) and [0079](decisions/0079-retained-symbol-sessions-and-pin-placement.md).

## Intended workspace

Use one bottom pill strip overlaid along the lower canvas, following [ADR 0129](decisions/0129-interface-palettes-and-bottom-editor-pills.md). Open project sheets and template drafts appear together and remain available when another editor is active. Selecting a tab restores that editor and updates the ribbon, explorer, properties and status to its context. Keep the existing shared explorer/properties collapse controls and workspace dimensions.

```text
File   Edit   View   …
Contextual ribbon
┌─────────────┬─────────────────────────────────────────┬─────────────┐
│ Explorer    │                                         │ Properties  │
│             │             Active editor               │             │
│             │                                         │             │
│             ├─────────────────────────────────────────┤             │
│             │ (001 Overview ×) (Template: Border • ×) │             │
└─────────────┴─────────────────────────────────────────┴─────────────┘
Selection / prompt                              Units / Zoom / Grid
```

The example wraps labels for readability; the actual strip stays on one fixed-height row with scrolling and an open-editor list for overflow. It must stay visible in both sheet and template modes.

The current strip covers schematic, cover and drawing-list sheets, one template draft and multiple symbol drafts. Future pinout, component and footprint editors join this presentation when they exist. Each supplies a runtime target, label/dirty state, contextual surfaces and guarded activation/close behavior; it retains its own coordinate, selection, command and history contracts. Settings dialogs and transient menus retain their current interaction model; a general docking framework is unnecessary for this slice.

## User interaction contract

- Opening a sheet from the explorer or a drawing-list link creates a tab or focuses its existing tab. Creating a sheet opens it. Other sheets remain discoverable in the explorer without becoming tabs automatically.
- Initial project load opens its first available sheet, matching today's starting page. Closing the final sheet tab shows an empty editor with the project explorer still available; an ordinary snapshot must not reopen it.
- Opening a template creates or focuses its one retained draft tab; replacing it requires its lifecycle guard. Multiple independent template drafts remain planned. Symbol drafts already use open-or-focus sessions keyed by definition/opening revision. Switching to a sheet keeps retained drafts open.
- Tabs show a sheet number/title or a template name and kind. Disambiguate duplicate labels with project/document or source revision information in labels/tooltips. Renaming updates the label without changing identity.
- Clicking activates; an explicit close button closes. Dragging reorders within the strip, with a menu/keyboard alternative. An overflow list includes every open editor and reveals the selected tab.
- Save and Undo/Redo operate in the selected editor's owning session. Sheet tabs share project history; template drafts have independent histories. Undo on one sheet can affect another sheet in the same project, as it does today.
- A sheet tab's modified indicator describes unsaved changes to its owning project. All tabs of a dirty project may therefore show the indicator; explain this in its accessible label/tooltip. Template/symbol indicators describe that draft alone. Do not invent per-sheet save checkpoints.
- Closing a sheet tab closes only the view, preserving the project and all edits. Closing a dirty template draft offers Save revision / Discard draft / Cancel. Failed publication retains the tab, draft and history. A saved library revision is never retracted by closing or project undo.
- Close project is distinct from Close tab and checks the owning project's dirty state even when none of its sheets are visible. Quit checks every retained project and draft, including inactive editors. Pending fields and gestures participate in lifecycle protection.
- Saving a template publishes a revision; importing/adopting it into a project remains an explicit separate operation. Activating its tab never changes sheet template pins.
- Each tab restores its camera and reconciled selection; template variants retain their own camera/selection within the draft. Deleted objects cannot be restored as selected targets.

## Session ownership and routing

Keep three distinct concepts: an open project/template controller with committed history, a tab referencing that controller's content, and transient presentation state such as camera, selection and focus. Closing or reordering a sheet tab cannot mutate the project.

Use an explicit editor target at the application/bridge boundary. The following multi-project/multi-template target contract is partly future integration; current single-template limits still apply. A sheet target contains its runtime project handle and stable sheet identity; resolve its current logical drawing-document owner from the project. Moving a sheet between documents must not create a second tab. A template target contains a process-local template session handle; its selected variant is explicit context within that session. Transport handles/revisions as strings.

One template tab represents one complete family draft because `TemplateDocument` histories and publication cover a complete family. Variants remain selectable inside that editor. Reopening the same saved source family revision focuses its existing session rather than creating competing copies. Retain the source-opening key separately from the latest published revision so Save cannot make duplicate-open behavior ambiguous. Distinct source revisions may have distinct, clearly labelled sessions; creating a fork must be deliberate.

The first slice may retain the single desktop project, but must introduce an explicit runtime project target and avoid labels, paths or persistent ProjectId as tab keys. Later integration makes `ProjectWorkspace` the authoritative project owner; do not clone `Document` into tab controllers. Template sessions own `TemplateDocument`s; symbol sessions own `SymbolDraft`s; the template publisher/catalogue remains a shared library service outside all project/template undo histories.

Activation is a guarded workspace operation through the existing action registry/router/dispatcher. It must not change document revisions or history. Use registered operations for activate/open, close, next/previous and reorder, with parameterised targets where appropriate. Menus, tab controls, command search and keyboard use the same handlers and monotonic input sequence. Keep tab metadata/layout outside project/template persistence.

Capture editor identity and revision before asynchronous work. A response can update its originating live session, but must not replace another active editor's inspector, selection or tool state. Closed/reloaded targets reject stale work. Native file choosers capture their original project target; an inactive template's existence must not block opening/saving a project once routing and lifecycle checks are explicit.

## Switching and focus

Use one activation guard for tab clicks, explorer/link navigation, menus and shortcuts:

1. Respect modal, text/IME and current operation ownership. Do not intercept typing or leave a half-completed key sequence active in another editor.
2. Complete valid contextual fields through the existing field-completion path before activation. Invalid fields retain the original editor, visible error and field focus. Explicitly staged operations still require their normal Apply/Revert decision.
3. Block switching during unfinished placement, drawing, drag and table gestures until the user finishes or cancels. First delivery does not suspend live tools or implicitly commit/cancel them.
4. Capture current camera/selection, activate the requested live target, then restore its reconciled state and context. If activation fails, preserve the original editor and focus.

Expose accessible tablist/tab/tabpanel semantics, selected state, visible focus and individually labelled close controls. Arrow/Home/End move tab focus; Enter/Space activates manually so focus navigation cannot accidentally complete fields. Register cycling and close actions with platform-appropriate bindings after checking existing keymaps. Reordering must work without a pointer.

Pane collapse state remains shared session state. Retain each editor's explorer expansion/scroll and contextual selection without keeping every heavy canvas active. Render the active scene; retain lightweight inactive presentation state and the authoritative Rust sessions. Avoid discarding exact pending input text as a side effect of rebuilding a pane.

## Remaining session extensions

The shared strip, guarded activation/close/reorder/overflow, deliberate all-sheet-tabs-closed state and per-sheet camera/selection are delivered. Symbol sessions now have independent draft histories, checkpoint/lifecycle and presentation state. The remaining work is tracked once in [roadmap R8](roadmap.md#ordered-work):

- Replace the optional template editor with retained sessions, preserving family/variant ownership, source-opening keys, duplicate-source focus and shared publication services. Verify independent Save/Undo and aggregate dirty close/quit.
- Integrate `ProjectWorkspace` into host/bridge with explicit runtime project envelopes, location deduplication/reservation, target-bound choosers and multiple explorer roots. Same-lineage copies must not share tabs/history/save bindings.
- Define durable preference restoration separately from unsaved-draft recovery. Frontend reload currently begins with the first available sheet.

Split groups remain optional later scope. Before allowing a sheet in several groups, define independent cameras and focused-group routing over shared project history. Floating editor windows require their own lifecycle contract; the detached symbol browser does not implement them.

## Acceptance and verification

Browser workflows use real Rust state, not tab labels alone:

1. Open two sheets and a template; switch repeatedly and verify camera/selection, correct ribbon/properties, and stable pane bounds. The strip stays visible in every mode and in a narrow window.
2. Edit a sheet, switch sheets, undo and save: verify shared project history and actual save/reopen. Closing every sheet tab leaves edits in the project and quit remains protected.
3. For the multiple-template extension, open two template families; edit/undo/save one and verify the other draft and project stay unchanged. Save a revision and verify project pins remain unchanged.
4. Reopen an existing target without duplicate tabs; rename/reorder/move a sheet without changing identity. Removal closes its view; undo restores document content without automatically reopening a deliberately closed tab. Reload reconciles surviving identities and clears stale selections/proposals.
5. Exercise valid field completion, invalid-field refusal, IME, active tools, staged fields and keyboard focus. Cancelled activation preserves the old editor and exact input text.
6. Close inactive/active tabs, cancel dirty draft close, fail publication and attempt quit with inactive dirty sessions. All unresolved sessions survive failures and cancellations.
7. Deliver delayed requests/replies across activation, close and reload; verify correct targeting, revision checks and one monotonic input stream across browser/native delivery.
8. Test pointer and keyboard reorder, accessible focus/activation/close and overflow access to every editor.

Add focused headless/bridge lifecycle regressions for ownership and failure cases. For implementation run `cargo xtask full`, `cargo xtask ui` and `cargo xtask desktop` on the available native host. Browser tests do not establish native shortcut/dialog correctness; report actual macOS/Linux/Windows validation separately. See the implementation checklist for the delivered slice and verification results.
