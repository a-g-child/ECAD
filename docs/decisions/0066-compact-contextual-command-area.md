# 0066 — Compact contextual command area and clear sheet opening

Status: implemented; verification is recorded in the implementation checklist.

## Decision

Drawing and template ribbons share compact two-row Selection, Insert, Draw, Arrange, contextual and View groups. The first four groups and View keep matching positions and reserved widths between editors. The contextual slot contains existing Electrical commands for sheets and existing Tables commands for templates. Selection-dependent availability changes controls without moving the group or changing shell/ribbon height.

Show working applicable commands only: template ellipses remain available, while unimplemented sheet ellipses, circle, border and table-insertion tools are not implied by the shared layout. Template Move retains its existing selected-artwork interaction contract. Library prototypes remain explicitly labelled planned outside the normal drawing command groups.

Undo/Redo live in shared quick access rather than being repeated in File and Template ribbons. Save remains in quick access and the File lifecycle surface; its accessible label follows the active document. Infrequent template New/Open, numeric artwork management, field revert, library refresh/import, close and explicit discard move into Template actions. Drawing defaults, sheet management and reports remain available through File/menus/palette and Drawing actions. Align/Distribute use More arrangement commands alongside the frequent transforms.

`ribbon-definitions` owns only placement/captions/icons and the two working editor adapters. `ribbon` renders those groups. `commandMenu` supplies a bounded native dialog with keyboard focus trapping, Escape/outside dismissal, focus return and context captured before opening. Its buttons close the menu and use the existing action dispatcher; no command edits document data from the view. Opening/dismissing a management menu preserves pending sheet input. The top bar explicitly supplies workspace focus so shared history commands cannot accidentally retain modal input context after a dialog closes.

## Shared action presentation

`action-controls` presents registry availability and effective keymap shortcuts on action buttons across quick access, ribbons, management dialogs and menus. Shortcut captions/tooltips use the projected binding rather than hard-coded E/T/P/W/M/R/F suffixes. Unbound/remapped actions cannot retain an obsolete suffix. Unavailable-state explanations use readable labels, with a generic fallback instead of internal enum names. Palette explanations use the same formatter. Applicability, protected text/IME input, native repeats, original targets/revisions and dispatch remain owned by the existing registry/router/controller contracts.

Select remains the existing presentation-only canvas focus affordance, not a new model operation or alternate tool dispatcher. Moving command controls does not change tool creation, table validation, save/publication, dirty-close choices, history or library adoption semantics.

## Navigation and dimensions

The shared document strip contains open-editor tabs and one labelled Open editors chooser. The chooser uses a stable list symbol instead of displaying a clipped second copy of the current document title. Full names and unsaved markers remain in its options and tab descriptions.

Open project sheet moves to the Project explorer, visibly labelled Open sheet with the current sheet type. It opens any project sheet through the same guarded activation path; it does not represent a second tab list or delete/close a sheet. An explicit disabled prompt handles an empty/all-tabs-closed workspace. The project navigator remains available through its reopening rail and registered View actions.

Shared CSS tokens own menu/status/pane-header heights, open/collapsed pane widths and compact command widths. The ribbon remains 96 pixels high; the available native minimum is still 960 × 640. Working sheet/template command groups fit that width without page overflow; panel scrolling remains a bounded fallback for smaller/other command surfaces. Pane resizing and durable layout preferences remain separate work.

## Verification and follow-up

New browser checks compare group geometry between editors at 960 × 640, preserve center bounds, verify contextual eligibility without layout movement, check the relocated sheet opener and shared history, exercise menu Escape/focus/pending-field retention and verify effective shortcut/unbound presentation. Existing tests now open secondary command menus explicitly and use shared quick-access history; actual Rust editing/publication/undo workflows remain exercised. Empty-sheet counts exclude the new disabled prompt.

Further frontend responsibility extraction and directory organisation follow stage 4 of [the task list](../ui-layout-tasklist.md). This layout does not introduce new editors, split groups, keymap editing, native menu parity or persistence schemas. Browser tests/native builds do not establish native interaction parity on Windows/Linux.
