# Keyboard and action model

The [shared contextual editor contract](contextual-editor-integration.md) defines control/tool reuse and captured field completion. Current delivery status and remaining work live in the [checklist](implementation-checklist.md) and [roadmap](roadmap.md); the source registry owns exact action inventory.

Status: a headless action registry, shared invocation dispatcher, logical-key router, and canonical keymap schema v1 are implemented. The first desktop prototype routes supported keyboard/menu/tool/palette actions through this core and protects typing. Comprehensive native accelerators, shortcut editor, and the broader interaction requirements below remain planned. See [decision 0011](decisions/0011-action-registry-and-keymaps.md).

Ribbon tabs use ArrowLeft/Right and Home/End with native control focus. Drawing/Electrical/Library/Review and contextual definition ribbons, menus and search share dispatch; explicit drawing actions target the canvas with captured revision/view/selection retained. File operations use the shared File menu and Quick access. Search commands is visible in the application header with its effective shortcut. Tab changes are transient workspace presentation and do not enter project history. See the original [fixed ribbons](decisions/0024-fixed-tool-ribbons.md) and their [File consolidation](decisions/0119-file-menu-and-search-access.md).

Within command search, Down/Up browse enabled result buttons and return to the search field. Enter in search runs its top result only if available; Enter/Space on a result retain native activation with repeats suppressed. Composition keys remain owned by the text input. Result descriptions, keywords, locations and effective shortcuts come from registry projections and shared surface definitions. See [command discovery](decisions/0118-command-discovery.md).

Main menus retain native disclosure/button semantics with local Down/Up navigation through enabled entries, Home/End, Left/Right menu switching and Escape/focus return. Long menus scroll inside the viewport. Opening or navigating menus does not finish pending text; the chosen registered command keeps its existing completion policy. Effective shortcuts come from the same registry projection as other surfaces. Composition and modified keys remain protected, and repeated native Enter/Space activation is suppressed locally. See [shared headers and bounded menus](decisions/0123-shared-headers-and-bounded-menus.md).

## Implemented first slice

| Action | Shipped shortcut | Scope |
| --- | --- | --- |
| Open project request | Primary+O | Application |
| Fit active drawing | F | Canvas |
| Undo | Primary+Z | Document |
| Redo | Primary+Shift+Z | Document |
| Guarded save | Primary+S | Document |
| Customize Drawing Arrange ribbon | Unbound; remappable | Document |
| Preferences (stable `workspace.appearance` ID) | Unbound; remappable | Document; shared by definition editors |
| Drafting / Inspecting / Reset workspace layout | Unbound; remappable | Document; shared by definition editors |
| Subsystem revision review | Unbound; remappable | Document |
| Cable part mapping review | Unbound; remappable | Document |
| Manufacturer part mapping review | Unbound; remappable | Document |
| Electrical connection reports | Unbound; remappable | Document |
| Properties | E | Canvas/project tree |
| Annotation input/creation | T | Canvas |
| Graphical polyline input/creation | P | Canvas |
| Existing conductor route input/creation | W | Canvas |
| Numeric selection movement | M | Canvas |
| Quarter-turn rotation request | R | Canvas |
| Mirror request | Unbound; remappable | Canvas |
| Origin alignment/distribution | Unbound; remappable | Canvas |
| Drawing fallbacks/creation presets | Primary+K, S | Document |
| Template text and graphics | Unbound; remappable | Template editor |
| Template pointer text/line/rectangle/ellipse and artwork move | Unbound; remappable | Template editor |
| Palette request | Primary+Shift+P | Application |
| Cancel placement request | Escape | Active canvas tool |

Primary resolves to Control for Linux/Windows profiles and Meta/Command for macOS. These are explicit initial choices, not native-platform validation. W requests a whole route for an existing electrical conductor. Interactive connection creation is implemented through the distinct Wire tool; its semantics must not silently replace W. T/P/W/M/R request typed input/placement; they do not create geometry without concrete parameters. Escape cancels a pending key sequence first, then may request tool cancellation on a subsequent press. T now has desktop annotation text/numeric/pointer controls with preview, Apply and Escape cancellation. In all text editors, Enter inserts a line break and Ctrl/Cmd+Enter applies; non-text numeric editors retain Enter to apply. P now places graphical paths: canvas clicks or numeric-field Enter add vertices, canvas Enter/Finish completes accepted vertices, Backspace removes the last draft point, and Escape cancels. The conductor-first W host surface now chooses an exact existing conductor before real endpoint placements and bends; it selects an existing same-view route without an edit.

All layout handlers accept generic exact preview/commit parameters, checked against the handler operation, captured selection/view, and original preview revision. Rotation requests require an explicit pivot and quarter-turn; mirror requests require a pivot and axis. Neither infers a selection centre or changes electrical endpoints. The desktop now opens explicit pivot/angle controls with R and exposes mirror through menu/toolbar/palette; Apply/Enter commits the reviewed proposal and Escape cancels. See [decision 0020](decisions/0020-desktop-orthogonal-transforms.md).

The M handler also accepts exact/pointer preview parameters and a closed preview for commit. Its preview result exposes candidate targets and exact geometry without changing history. Commit checks original revision, selection, and view; it never substitutes a fresh revision for the preview. The desktop M tool now provides pointer/numeric previews, reference selection, Tab candidate cycling, Alt suppression, Apply/Enter, and Escape cancellation; see [decision 0018](decisions/0018-desktop-move-proposals.md).

Layout requests retain the complete original selection. Supported origins belong to annotations, graphical polylines, and terminal anchors in the active view. Routes move through anchors; electrical objects have no inferred drawing origin. Unsupported/mixed-view selections disable the actions, and distribution requires three distinct objects. Layout parameters are validated in the core, including overflow and connected-route geometry; the desktop now provides reviewed origin alignment/distribution through Drawing, Edit and command search. Both actions remain unbound by default and remappable. Visual-bounds alignment and edge-gap controls remain planned.

The connection-report action is read-only and requires a current document context, with no selection or drawing view. It returns the actual terminal/wire/cable projection at that revision. It performs no save or export file IO; the desktop connection table is implemented, while export destination/writing remains pending.

The registry exposes stable IDs, descriptions/categories/search terms, requirements, availability reasons, optional checked state, repeat policy, and suggested bindings or an explicit unbound policy. Current built-ins are non-toggle actions. Every registered action can be remapped or explicitly unbound; underlying model functions are not automatically user actions. Preserve one action implementation for menu/toolbar/palette/context-menu/keyboard/native accelerator invocation. Typed requests retain the original revision/selection/view/optional anchor; replies get new input IDs and revalidate before commands execute.

The initial router uses logical characters, ASCII-letter normalization with explicit Shift, exact non-ASCII scalars, supported named keys, and F1–F24. It rejects overlapping exact/prefix bindings, including across application/document/tool scopes; mutually exclusive canvas/tree/inspector scopes may reuse keys. There is no implicit shadowing precedence or delayed direct-key fallback. User overrides replace an action's full binding list, including all contexts; an empty list unbinds. Unknown action IDs survive import/export and appear as compile diagnostics. Compilation failure never yields a partially installable effective map.

All application shortcuts are suppressed during text/numeric editing, modal UI, composition, or control-owned input, including Save/palette shortcuts in this conservative first policy. Hosts should leave protected input to the control's normal behavior. Document undo/redo are unavailable while protected input owns undo even for explicit menu/toolbar invocation. Sequences preserve their first anchor, cancel on target/focus/revision/tool changes, and do not reinterpret a mismatched continuation as a fresh drawing shortcut. Caller-supplied monotonic time drives timeout/deadline feedback without blocking; keymap replacement clears pending sequences.

Hosts must share one monotonic input-ID stream across native/web paths, reuse an ID for duplicate delivery, and flag repeats on native invocations too. Both router and dispatcher reject replay/out-of-order IDs; attempted failures consume IDs. Native accelerator callbacks must honor the same router decision for that input, including pending/failed sequences, rather than bypass it as an explicit menu click. This is a tested core/host protocol; physical OS focus/accelerator behavior still needs platform-specific acceptance. Palette and cancellation requests can be handled without a document; malformed parameters are rejected before document access. No input ID is persisted into project/keymap data.

Preference-file lifecycle/editor, physical-key bindings, OS-reserved diagnostics, comprehensive native focus/accelerator tests and renamed-action migrations remain extensions. Supported popups/tools already use the dispatcher. Keymap encoding is a standalone import/export contract, independent of project and library schema versions.

## Intent and coverage

Make common CAD work fast through direct, sensible keys, while keeping all eligible user operations discoverable and assignable. Plan input dispatch as infrastructure before individual features accumulate their own shortcut handling.

An action is a user operation such as starting a wire, moving a selection, aligning objects, opening Properties, or saving a document. It is not every internal Rust function or every possible assignment of a property value. Detailed property editing remains keyboard-accessible through ordinary controls rather than requiring an action for every field/value combination.

Every eligible action has a registry entry and can be bound. Common operations receive mnemonic defaults where practical; less frequent actions can use modifiers, sequences, or command-palette access. An unbound action is not inaccessible or impossible to map. Record the default binding policy explicitly rather than letting shortcut support depend on which feature author remembered it.

## Central action registry

Each action definition includes:

- A stable, non-localized ID, such as `drawing.wire.start` or `selection.align.left`.
- A user-facing name, category, description, and search terms.
- Context/applicability, enabled state, and a reason when unavailable.
- Invocation requirements, such as selection, cursor anchor, or a parameter dialog.
- Default shortcut candidates per platform and context, or an explicit unbound policy.
- Repeat behavior and any checked/toggle state.

Menus, native menu adapters, toolbars, context menus, shortcut help, and the command palette reference action identities. They must not duplicate their own action implementation. Shortcut displays come from the effective keymap, so a remapped key is reflected throughout the interface.

Distinguish UI actions from document commands. Starting a tool, changing zoom, or opening a dialog may not change the document. A completed wire placement or bulk property edit dispatches a validated application command and creates the appropriate undo record. The registry must not bypass that boundary or become a giant module containing every feature's business logic.

## Bindings and growth

Support single keys, modifier combinations, and multi-key sequences through one routing mechanism. Sequence bindings extend the available space without requiring a unique modifier combination for every future action. They are a supported mechanism, not a requirement to replace direct keys for frequent tools.

Use a declarative, versioned keymap with stable action references and no arbitrary action-count limit. Layer shipped defaults with user overrides and optional imported presets. Show conflicts and unknown action references during import; allow users to resolve them rather than silently dropping entries. Define migration behavior when an action is renamed or retired.

Provide a shortcut editor with search, key capture, assignment, removal, conflict inspection, reset, and import/export. Do not store arbitrary executable code in a keymap. Keep keymaps outside the shared electrical project by default.

## Context, focus, and targets

Contexts may include the document canvas, an active drawing tool, a project tree, an inspector, a text editor, and a modal dialog. Define a deterministic precedence and consumption model. The same key may intentionally mean different things in mutually exclusive contexts; ambiguity in overlapping contexts is a conflict.

Do not fire bare-letter drawing actions while editing a text or numeric field, composing characters through an input method, or interacting with a control that owns the key. Preserve navigation, copy/paste, selection, and native text undo. Application document undo should not steal an active text editor's local undo operation.

Make action targeting explicit. Selection-based operations use the current selection. Cursor-based tools use a well-defined canvas anchor or highlighted candidate. If hover fallback is supported, display the target and use documented precedence rather than unpredictably switching between hovered and selected objects.

Palette or menu invocation must not accidentally change the cursor anchor to the menu's location. Capture the applicable document context before opening transient UI, then revalidate it before execution. If an action requires a location and none is available, enter placement mode or request input rather than inventing a position.

Define Escape consistently for cancelling a preview, ending a tool, and dismissing transient UI. Active-tool shortcuts and temporary modifiers need visible feedback. Exiting a tool restores the appropriate drawing context.

## Conflict handling and event behavior

Distinguish simultaneous chords from ordered sequences. Define sequence timeout/cancellation, show pending sequence feedback, and detect prefix conflicts such as assigning both `W` and `W, A` in the same context. Avoid delaying frequently used single-key tools to accommodate ambiguous sequences; require explicit resolution.

Classify key repeat per action. Holding a pan/nudge key may repeat; holding a placement or delete shortcut must not accidentally generate uncontrolled document edits. Define grouping into undo steps for intentional repeated edits.

Normalize platform modifiers and handle keyboard layouts deliberately. Decide whether character-based mnemonics or physical-key positions apply to each binding category; do not accidentally assume a US keyboard. Make reserved or unavailable OS shortcuts visible and offer alternatives.

Native menu accelerators and webview keyboard handlers must invoke an action once. Centralize event routing, prevent duplicate dispatch, and avoid scattered global listeners. Dialog shortcuts and focus restoration require native-host verification.

## Discoverability and accessibility

Provide a keyboard-accessible command palette and shortcut reference generated from the registry. Search includes actions that are currently disabled, with an explanation of what is required. Actions needing parameters may open an input control rather than having a separate binding for each parameter value.

Keep visible focus, keyboard navigation, and non-pointer access to essential operations. Users should be able to disable or remap bare-character shortcuts when needed and use modifiers or sequences instead. Tooltips, menus, and help reflect effective bindings and platform naming.

## Keyboard acceptance workflow

1. With the canvas focused, invoke the registered routing/connection tool and show endpoint candidates. W keeps existing-conductor geometry-only semantics; the Drawing Wire tool has a separate create-connection workflow.
2. Place bends, complete the route as one document command, then cancel/end the tool predictably.
3. Invoke Properties through its assigned action and type a label containing `w`; verify no drawing tool starts.
4. Select several devices and invoke alignment from a key, menu, or command palette; all entry points use the same target and operation.
5. Remap wire placement and verify shortcut help and menus update. Save and reload the keymap.
6. Assign a key sequence to a less frequent action and resolve an intentional conflict without losing other bindings.

The current default table above is implemented. Editable preference lifecycle and comprehensive native keyboard acceptance remain separate work; the W host surface is implemented, while a shortcut preference editor remains future work.

## Verification requirements

- Unit-test context resolution, repeat policy, keymap merging, sequence/prefix conflict detection, and unknown action handling.
- Integration-test that keyboard, menu, and toolbar dispatch reach the same action and document command where applicable.
- Regression-test shortcuts during typing/composition, dialog focus, cursor-anchor retention, duplicate dispatch, and stale selection/context.
- Check registry coverage so eligible menu/tool operations are not accidentally unregistered or impossible to bind. Check default binding conflicts automatically.
- Verify native shortcuts and relevant non-US layouts on Linux, Windows, and macOS. Simulated browser key events alone do not establish native behavior.

## Open decisions

Choose the first keymap, sequence leader and feedback, hover-selection policy, scope precedence, keymap schema, and platform alternatives using representative drawing workflows. Keep interfaces extensible before selecting a shortcut library.

The desktop drawing-defaults editor is available through `drawing.styles.edit` from Drawing, Edit and command search, or Primary+K then S. The modal owns text and Escape input; Apply submits one guarded settings command and returns focus to the canvas. Named-style and creation-preset editing remain future UI work.

Project information uses `document.metadata.edit`, unbound by default and available from File, its menu and command search. The modal owns text input; Enter adds a line, Ctrl/Cmd+Enter applies, and Escape cancels. This edits project-owned values, with no implicit personal-profile lookup.

Company/contact profiles use `workspace.profiles`, unbound by default and available from File, its menu and command search. Profile text owns keyboard input. Save profile stores personal settings. The import preview updates when the saved profile or field selection changes. Apply import commits the reviewed project values. Close/Escape cancels the retained import preview. Project imports dispatch through `document.metadata.edit` with a closed revision-bound proposal.

Sheets and paper use `drawing.sheets.edit`, unbound and available from Drawing, Edit and command search. The paper context menu opens sheet properties. Sheet text supports multiline entry. The preview updates as fields change, and Apply sheet commits the validated draft. The editable sheet reuses CAD wheel/middle-button navigation and F fits the page; drawing shortcuts operate directly on schematic sheets through the validated source placement. Sheet ordering/removal use explicit undoable actions under the same registered handler.

`drawing.documents.edit` is registered with an unbound default for logical package metadata and membership commands. The current desktop marks its editor as planned/disabled; headless action dispatch and read projections are implemented. Existing sheet controls preserve owners, and flattened moves cannot silently reparent sheets.

The explorer has registered, deliberately unbound workspace.explorer.pages and workspace.explorer.electrical actions shared by header buttons, View menu and command search. Native summary/button focus supports Tab, Enter and Space for branch/page navigation; custom arrow-key tree traversal is not yet implemented. Mode switches preserve drawing selection, and unfinished tools block page/mode retargeting. See [decision 0035](decisions/0035-project-page-and-electrical-explorers.md).

Project-root Properties reuses document.metadata.edit with the displayed label Project properties and a combined metadata/template-default transaction. The deliberately unbound drawing.sheet.new_schematic, drawing.sheet.new_cover and drawing.sheet.new_list actions share project-menu, File-menu and command-search entry points. Creation remains a reviewed operation. Generated list links use native focus/Enter and the guarded sheet navigator; table rows have no electrical selection identity.

Planned template-editor actions target an explicit editor workspace/session/revision and activate through a contextual ribbon, menus, properties and command search. Template commands/history are independent of project drawing commands/history; active text/IME and unfinished tools retain ownership. See [the template-editor plan](template-editor-plan.md).


Shared editor tabs register `workspace.editor.activate`, `workspace.editor.close`, `workspace.editor.next`, `workspace.editor.previous`, `workspace.editor.move_left`, `workspace.editor.move_right` and `workspace.editor.reorder`. They are deliberately unbound defaults and share the existing dispatcher/input stream across sheet and template contexts. View/menu/search and tab controls use these operations. Arrows/Home/End move tab focus; Enter/Space activates manually. Valid contextual fields complete before switching, while invalid/staged fields, IME and unfinished gestures retain their editor. See [decision 0061](decisions/0061-shared-editor-tabs.md) for the first slice and lifecycle limits.

## Pending sheet inspector input

Sheet field completion uses one captured inspector proposal through the same bridge/input stream. Tab/blur, Enter/Apply and accepted choices complete it; Escape reverts it. Text and IME retain local keys. Selection and guarded editor activation finish valid input first and keep invalid fields visible. Pane visibility and command search preserve pending values.

Explicit menu/ribbon/palette invocations complete pending document fields before dispatch and use workspace/canvas focus while retaining their intended targets; keyboard delivery keeps core text/composition/repeat protection. Registered editor-navigation requests use the existing activation adapter. A mutation shortcut that reaches the bridge with unresolved fields is rejected rather than rebasing its targets. Native close/quit/open/save-as protect registered pending input; frontend reload offers an explicit revert for an interrupted draft. See [decision 0065](decisions/0065-captured-sheet-inspector-proposals.md).

## Compact command menus

Common drawing/template groups retain fixed command tracks. Shared quick access owns Undo/Redo and contextual Save. Secondary management and arrangement commands open bounded dialogs with native Tab focus, Escape/outside dismissal and trigger focus restoration. Each menu captures targets/revision before opening and dispatches the registered action after closing; opening a menu does not commit pending property text. The top bar supplies workspace focus for explicit commands after modal workflows. Registry-projected shortcuts drive captions/tooltips, and the palette shares readable availability explanations. The Pages tree opens project sheets. The bottom editor pills and Open editors chooser activate open sheets through guarded navigation. See [decision 0066](decisions/0066-compact-contextual-command-area.md).


Device placement adds deliberately unbound `drawing.device.place` (Place symbol) and `drawing.symbol.place` (Place existing device representation) actions. Both are available in Drawing → Electrical and command search, require a live schematic view, and declare symbol-placement input. Library also exposes Place symbol through the same action. The chooser previews saved/generic bodies and complete pin mappings; Enter starts pointer placement, while the explicit Place device/Place representation buttons retain exact-coordinate placement through shared unit controls. The stable action IDs and keymap bindings are unchanged. Existing Move/drag input handles complete representations. Mirror selection also handles complete representations and owned pins through the existing pivot/axis controls; placed-symbol rotation remains unavailable. Text/IME in the placement dialog retains control focus.


Symbol definition editing uses the same registry and monotonic dispatcher with its own captured draft revision/history. Its unbound operations are `symbol.open`, `symbol.new`, `symbol.apply`, `symbol.draw.line`, `symbol.draw.rectangle`, `symbol.save`, `symbol.close`, `symbol.discard`, `symbol.pin.add` and `symbol.pin.remove`. Pin removal uses the captured local pin ID and core eligibility; symbol/template eligibility share one retained query adapter. Normal Save in a symbol tab uses its project/library owner; explicit `symbol.save` bundles a project revision; Undo/Redo target that draft, and Fit/pane toggles/command search/editor-tab operations retain their shared contracts. Existing representations remain pinned. Symbol/annotation placement share Tab snap cycling, Alt suppression, exact unit fields and Escape cancellation; final canvas clicks enqueue their own coordinates before commit drains the latest preview.

Sheet authoring adds unbound `drawing.conductor.create` (Draw wire, shown as Wire) and `drawing.selection.delete` (Delete/Backspace with canvas focus), extending the shared registry. The W binding still targets `drawing.route.create` for an existing conductor; it is not silently reassigned. Wire accepts floating start/end positions and explicit real-pin attachments, shared Backspace/Enter/Escape path keys, Alt snapping suppression and a current-elbow control. Matches require an explicit existing/new conductor choice. Delete now removes selected devices/whole wires and dependent representations from the project; the unbound `drawing.selection.remove_from_drawing` action retains the former view-local removal behavior (ADR 0162); text/IME/control focus keeps its normal keys. Menus, ribbon, palette, keyboard and invocation validation use the same action registry/dispatcher. See [decision 0073](decisions/0073-sheet-deletion-and-terminal-connections.md).

The unbound canvas action `drawing.route.edit_segment` (Edit wire path) brings the current inventory to 79. Edit menu and command search open numeric segment editing; direct canvas dragging uses the same registered commit path. Enter applies a valid proposal and Escape cancels. While a wire section is selected, Delete/Backspace applies an electrical cut directly through the same registered Delete action; Undo restores the full affected state. No acknowledgement checkbox is required. No key falls back to whole-route deletion. Escape returns to whole-path selection. During Edit wire path, Collapse section directly validates and applies its captured connected replacement through this same action. Delete/Backspace do not invoke collapse. Native fields retain local Delete/Backspace. Existing W routing meaning is retained.

Drawing sheets add unbound `drawing.grid.toggle` and `drawing.grid.settings`, extending the shared registry. The footer click, long press, right-click, Shift+F10, Edit menu and command search use these registry actions. Visibility and snapping settings are workspace preferences, not document edits.

The existing grid actions now apply to the active sheet, template or symbol context through the same dispatcher and footer. Switching tabs restores the corresponding grid preferences; no additional action identity or default binding is introduced.

The symbol catalogue adds 14 unbound centrally registered operations under `library.symbols.*` plus `symbol.library.publish`, extending the central registry. Current inventory is determined by the source registry, not historical slice counts. The browser tree supports arrow/Home/End navigation; revision selection is explicit, and editing/placement retains captured identities. Publication and catalogue metadata remain outside project undo. The detached browser and host-coordinated input routing are implemented; see decision 0078.


Retained symbol sessions add unbound `symbol.pin.place` and `symbol.selection.duplicate` actions (inventory 97). Place pin uses repeated pointer previews and the shared grid/Alt policy; each accepted pin is one local undo step, and Escape ends placement. Delete/Backspace reuses `drawing.selection.delete` with the active definition's captured pin/path selection and eligibility. Text/IME/control-owned input stays protected. Explicit symbol drawing, pin and duplicate toolbar operations return focus to the symbol canvas, allowing subsequent canvas shortcuts. Every tab retains an independent history/checkpoint and owner-aware Save/close behavior; hidden dirty drafts protect native quit and project replacement. See decision 0079.

`drawing.symbol.update` (**Review symbol revision**) is an unbound, canvas-selection action exposed by Drawing → More… → Review symbol revision and the command palette. Its captured targets must be same-definition symbol occurrences on one sheet. The review chooses an exact body and complete real-terminal mappings; adoption goes through the same dispatcher with the original project revision/selection and a closed preview. Escape/Cancel ends the review without an edit. Pending reviews protect navigation and native lifecycle operations. See [0084](decisions/0084-explicit-symbol-revision-adoption.md).

Symbol identifier text now drags independently through the captured pin's existing preview/commit/cancel path; Escape cancels the gesture and normal draft Undo/Redo restores its exact offset. The connector position and real-terminal mapping stay fixed. Pointer labels/pins/artwork share grid snapping and Alt bypass; exact offset inputs remain unsnapped. Symbol **Grid…** exposes the existing `drawing.grid.settings` action. No new global shortcut listeners or action identities are introduced. See [0085](decisions/0085-symbol-connector-graphics-and-identifier-placement.md).


`reports.diagnostics` (**Project diagnostics**) is deliberately unbound and available through Reports, Drawing → More… and command search. It lists valid unconnected-terminal/free-end drafts with captured typed locations. Links reuse guarded sheet activation and selection/inspection; stale revisions require explicit refresh. W and `drawing.route.create` now share the conductor-first chooser through Edit, Drawing → More… and command search, retaining geometry-only semantics and cancellation/history guards. See [0087](decisions/0087-project-diagnostics-and-conductor-first-routing.md).


Saved-template selection remains within registered sheet/project-properties actions; no new shortcut or action identity is introduced. Creation, reassignment and per-role defaults share the same keyboard-accessible saved chooser and immutable-body preview. Browsing remains read-only, while captured catalogue tokens reject replaced choices and stale project revisions. See [0088](decisions/0088-shared-saved-template-choices.md).

`template.duplicate` and `template.save_as_new` are unbound template actions available in the contextual ribbon and command search. Duplicate protects dirty drafts; both protect pending fields/gestures and captured revisions. Save as new publishes outside project undo and advances the editor revision only after success. See [0089](decisions/0089-template-definition-copies.md).

`drawing.templates.update` (**Review template revision**) is unbound and shared by Edit, Drawing → More… and command search. A retained revision-bound review owns selected sheets, exact saved bodies and explicit variants; pending fields/gestures must complete first. Preview/commit/cancel share the monotonic input stream and block unrelated editor/lifecycle operations. See [0090](decisions/0090-reviewed-template-revision-adoption.md).

The existing `drawing.templates.update` review now includes document defaults, every inheritor and explicit custom field copies/literals/default resets. No new global shortcuts are installed. Schema and sheet-entry controls use the existing captured template-property/sheet preview commands and composite field completion. See [0091](decisions/0091-document-defaults-and-sheet-entry-values.md).

Edit wire path (`drawing.route.edit_segment`) also offers interior vertex selection and exact X/Y coordinates. Interior route handles use the same registered action, closed proposal, shared pointer capture and Escape cancellation. Endpoints remain fixed; no drag operation reconnects electrical objects. See [ADR 0092](decisions/0092-interior-route-vertex-handles.md).

`drawing.conductor.termination` (Review wire endpoints) is available through Edit, Drawing command search and the shared registry for one selected conductor or its route. It has no default shortcut. The captured modal reviews all views; Escape/Cancel preserves history, and Apply uses a closed proposal on the shared monotonic input stream. Endpoint dragging remains geometry-only/unavailable rather than a reconnection shortcut. See [ADR 0093](decisions/0093-reviewed-conductor-termination-changes.md).

`project.cables.edit` (Cables and cores) is a project-scoped, unbound operation exposed through File, Edit and command search. It uses the shared registry/dispatcher, captures the project revision and keeps text/IME input local. Preview validates complete membership and explicit source transfers; Apply is one history transaction. Escape/Cancel preserves project/history and rejects replaced review identities. See [ADR 0094](decisions/0094-reviewed-cable-core-assignment.md).

The existing `project.cables.edit` review also accepts an additive New spare cores count (0–128). It uses the same captured proposal/Apply boundary; Preview retains new IDs without editing the document, and Undo removes exactly that creation. Text/IME protection and matched cancellation apply to the count as to other draft fields. See [ADR 0095](decisions/0095-reviewed-spare-core-creation.md).

Diagnostic Review wire endpoints / Review cable links retain the original report revision and physical target and use the existing registered action dispatcher. They do not borrow active-selection availability or rebase after completing pending fields. Captured endpoint eligibility is checked against the actual conductor, and stale callbacks require Refresh. Shared tool/editor locks and text/IME protection remain active. See [ADR 0096](decisions/0096-actionable-cable-and-spare-diagnostics.md).

`project.wires.number` is an initially unbound document action for explicit real-conductor selection. Its menu, palette and remapped keyboard entry share registry availability and dispatch. The retained numbering review uses the same monotonic input stream and placement cancellation as other tools; text/IME input and native repeats remain protected. Captured selection, revision and accepted numbers cannot be substituted by a later delivery ([ADR 0100](decisions/0100-reviewed-batch-wire-numbering.md)).

`project.junctions.create` (**Create junction or splice…**) and `reports.devices.export` (**Export device inventory CSV**) are initially unbound document actions shared by menus, palette and remapped keyboard input. Creation retains the original project revision, explicit free ends and complete route-removal approvals; invalid preview input revokes the older token before parsing. Commit/cancel use the shared monotonic input stream and protect text/IME. See [ADR 0103](decisions/0103-reviewed-junction-and-splice-creation.md).


The unbound document actions project.terminal_bridges.edit and reports.terminal_bridges.export share registry availability and dispatch with Edit, Reports and command search. The retained bridge review captures targets/revision, invalidates edited previews and shares monotonic native/browser input IDs. Cancel/Escape preserves history and IME composition stays local. See [ADR 0104](decisions/0104-installed-terminal-bridges.md).

The existing project.cables.edit action now captures complete pair/screen/bond construction previews within its cable review. reports.cable_structure.export is an unbound document action shared by Reports, command search and remapped input. Both retain captured revisions, monotonic inputs, invalid-preview revocation and local text/IME protections. See [ADR 0105](decisions/0105-cable-pairs-screens-and-bonds.md).

The unbound document actions project.hierarchy.edit and hierarchy.back share Edit, command search and remapped dispatch. Explicit hierarchy link/core placement activation uses the existing workspace.editor.activate dispatcher with original revision/sheet and exact destination identities. Hierarchy review and navigation share the monotonic input stream, active editor/tool/inspector guards and IME protections. Return navigation changes workspace state without creating project history. See [ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md).

Connection-label authoring uses the unbound registered `project.connection_labels.edit` action. Canvas label actions and the captured dialog protect control-owned keys, repeats and IME; all commits/cancels share the host input stream. See [ADR 0108](decisions/0108-desktop-connection-label-authoring.md).

Preferences category tabs use Up/Down and Home/End locally. Primary+F focuses preference search; Enter in search focuses a matching field. Escape clears a nonempty search before cancelling the modal. Native radio/checkbox controls keep arrow/Space behavior. Composition and repeated native button activation remain protected; all document/editor guards still apply. See [ADR 0124](decisions/0124-navigable-workspace-preferences.md).


Select other remains an unbound registered action. With one visible drawing
representation selected, canvas Shift+F10 / Context Menu and View/command search can
start picking without moving the pointer. The picker uses verified rendered
samples of that selected object; it neither pans nor chooses an arbitrary object
from a multiple selection. Actual pointer context menus retain their clicked
point. Stale camera/revision/view/sheet pointers and changed keyboard anchors
cannot retarget delayed replies. See [ADR 0135](decisions/0135-keyboard-overlap-starting-points.md).


The Select other checkbox supports keyboard Add to selection. Shift+Enter on a
candidate also adds (with composition/repeat protection), while Enter replaces.
Add is a union rather than the normal Shift-click toggle. Canvas Context Menu /
Shift+F10 now retains selected groups and dispatches whole-group actions. A group
without one selected keyboard anchor still needs an explicit fresh pointer for
overlap picking. See [ADR 0136](decisions/0136-additive-picking-and-selection-menus.md).


Exact position disclosures keep native Enter/Space/Tab behavior during active
drawing tools; Escape still reaches the tool cancellation path. Held disclosure
activation and coordinate Enter do not repeatedly toggle/add. Coordinate IME
input is proposed after composition ends. Path canvas Enter finishes accepted
vertices, while coordinate Enter adds the entered point. See [ADR 0138](decisions/0138-path-and-shape-tool-guidance.md).


Movement/layout numeric fields defer preview requests until composition ends.
Repeated Enter/Escape do not repeatedly apply or cancel. Their shared exact-position/
pivot disclosures retain native Enter/Space/Tab behavior, with Escape cancelling
through the existing tool action. Move snap cycling remains available from the
canvas; focused controls keep their normal navigation.


Wire retains canvas Enter to finish a valid explicit connection choice, Backspace
to revise accepted intent, and Escape to cancel. Its footer controls keep native
button/combobox input ownership. Keys and Alt release cannot enqueue new previews
while a connection commit is pending. Route segment/vertex numeric fields defer
previews during composition and ignore repeated Enter/Escape. Their native Exact
geometry disclosure retains Enter/Space/Tab, while Escape follows the existing
registered cancellation path.


The registered palette entry/Ctrl/Cmd+Shift+P also hosts Design objects search.
Commands is the opening default; Tab to the native Search in radio group and use
its arrow keys to change modes. Result browsing uses the same Down/Up/Enter and
composition/repeat protection as commands. Physical results reveal their exact
explorer row; sheets use original-revision editor activation. Pending input is
never completed merely to navigate a search result. Recent command choices hold
IDs only for this session and capture fresh targets on each palette opening.

`reports.trace` (Trace physical connections) is an unbound document action for one
terminal, conductor, terminal anchor or conductor route. Reports, command search,
Review Inspect and captured object menus share registry availability/dispatch.
It returns a read-only physical component; it does not edit topology or enter a
placement tool. Pending property input and IME retain ownership. See
[ADR 0142](decisions/0142-physical-connection-tracing.md).

`reports.continuity` (Trace continuity) is a separate unbound action with the same
single physical seed and protected input policy as `reports.trace`. It observes
declared bridges, fixed links and screens without changing physical endpoints.
Refresh retains its original seed and continuity mode. See
[ADR 0143](decisions/0143-declared-continuity-tracing.md).

Repeated schematic placement is an explicit completion choice of the existing
registered creation commands, not a new shortcut or action ID. The floating tool
footer uses native Apply → Place another → Cancel navigation. Ctrl/Cmd+Enter (or
numeric Enter) remains one-shot; repeated activation keys cannot commit extra
placements, and ordinary multiline Enter/IME keep text ownership. Escape cancels
only the next uncommitted preview. See
[ADR 0144](decisions/0144-explicit-repeated-sheet-placement.md).

Wire drafting also accepts double-click to finish floating. Drag a free-end hover grip, release to accept the first new bend, then continue with ordinary clicks. Escape cancels the full continuation; Enter finishes the current closed preview. W retains its existing conductor-first workflow. See [ADR 0151](decisions/0151-floating-wire-drafting-and-continuation.md).

The existing Draw wire action also owns floating-end and section joins. Click a highlighted route target to validate and connect directly; Undo reverses it and Escape cancels an unfinished draft. Hover alone cannot commit a join. The ordinary W geometry-only operation rejects electrical join proposals. Pulsing honours reduced motion; Alt bypasses pointer connection magnets. See [ADR 0152](decisions/0152-explicit-wire-joins-and-junction-targets.md).


Move (M) retains the explicit reference/coordinate tool, also available as **Move precisely…** in object and group context menus. Dragging does not open that panel and release commits once. See [ADR 0153](decisions/0153-direct-undoable-edits-and-explicit-precision.md).


Numbering, junction/bridge/cable/mapping and subsystem/template adoption forms now validate automatically. Apply drains the latest proposal before committing; Ctrl/Cmd+Enter in part/subsystem forms directly applies rather than first requesting Preview. Compose and protected-control ownership remain intact. Remove bridge and Collapse section are direct undoable operations; real mapping choices and external publication/lifecycle decisions remain explicit. See [ADR 0154](decisions/0154-automatic-form-previews-and-single-apply.md).

Cable library operations use the registered `library.cables.*` family (open/new/save/category/category_remove/remove/restore/reload/use), shared by Library/Edit/command search and the explorer's strict captured payloads. These actions are unbound by default. Text/IME input remains local; project Undo never rewrites the external catalogue. Unfinished library fields require Save/Revert before project/lifecycle operations; exact catalogue versions and monotonic input IDs reject stale/replayed mutations. Create-from-type opens the existing validated cable/core review rather than bypassing its project Apply. See [ADR 0155](decisions/0155-generic-cable-library-and-core-count-presets.md).

Alt-click toggles wire spans into the transient multi-segment selection. Drag a selected span to nudge the group through the existing `drawing.route.edit_segment` action; its numeric editor accepts shared X/Y offsets too. Escape cancels a drag first, retaining the group, then clears the group on the next press. Captured contexts include the exact original span map in sequence matching. Whole-object electrical deletion/layout is disabled for this selection; ordinary single-section cutting remains separate. No new global listener, shortcut binding or action ID is introduced. See [ADR 0163](decisions/0163-multi-wire-segment-nudging.md).


The existing span-nudge action also accepts `cable_segments` captured beside
`route_segments`. Alt-click can mix wire and cable spans; the owner union, original
indices and view are validated together. Key-sequence matching includes both maps,
and the same whole-object delete/layout guards apply. No shortcut or action ID is
added. See [ADR 0170](decisions/0170-cable-appearance-and-span-groups.md).


Live object labels use the existing `drawing.selection.move` and layout dispatcher.
Clicking caption text captures its typed owner label, not the parent electrical
object. Drag/precise movement share revision-bound previews, snapping, Enter/Apply,
Escape cancellation and exact undo. Label-only Delete cannot remove the owner.
No new shortcut, global input listener or action ID is introduced; see ADR 0171.

With a schematic canvas focused, **Primary+C** copies its selected objects
and **Primary+V** pastes from the current project's drawing clipboard.
Primary is Command on macOS and Ctrl on Windows and Linux. Text fields retain
ordinary text copy and paste. See [sheet copy and paste](drawing-workflows.md#copy-and-paste-sheet-objects).
