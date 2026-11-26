# 0090 — Reviewed template revision adoption

Status: implemented; current verification is recorded in the capability checklist.

## Decision

Edit → Review template revision, Drawing → More… and command search share the unbound `drawing.templates.update` action. The project review reads saved bundled/local-library bodies without opening an authoring draft or advancing its publisher observation. Show current exact pins, owner documents and explicit/inherited intent for every saved-template sheet. Users choose one definition/revision and check the sheets to update; no recommendation or UUID order selects a newer revision automatically.

Preserve the source variant identity where it exists in the chosen revision. An absent variant remains visibly unresolved until the user chooses a target variant. Never infer mapping from names, order or cell position. The core validates every selected sheet's definition and complete target variant map. Retained legacy layouts remain visible as current pins but cannot become new assignments before repair. Immutable conflicts and unavailable libraries remain visible through the shared saved catalogue.

Preview retains one closed import plus selected-sheet replacements at the original project session/revision. Show current/proposed live frames with actual field values and unchanged schematic placement, exact paper changes, text overflow markers, title-block fit and generated drawing-list capacities/uncovered entries. Include coverage of other list sheets because changing one page's capacity can redistribute generated rows. Do not create pages, shrink source geometry or change electrical content to make a layout fit.

An updated inherited sheet becomes an explicit target pin. This makes the review's selected-sheet scope exact while its document default, creation defaults and unselected siblings remain pinned. An equal effective pin is a no-op and preserves inheritance/redo. Commit imports the reviewed complete body and all chosen assignments in one project transaction. Undo restores exact assignment/paper/inheritance intent and removes only newly imported bodies; redo restores the same body. Library publication and recommendations remain outside project undo. The project reopens offline.

The retained review protects editor navigation, Save As, Open/New and native close/quit. Its proposal token participates in the native lifecycle key. Pending inspectors and active gestures must complete first. Preview failures invalidate earlier commit tokens; replacements and cancellation cannot release old callbacks. Commit uses the closed proposal without rereading the source library. Shared monotonic input/replay handling and the registry/dispatcher apply to all delivery paths.

## Boundaries and revisit conditions

This slice adopts selected sheets across the project within one definition at a time. It does not change document defaults or creation defaults as a side effect. A future document-default adoption review must explicitly include every inheriting sheet and its variant rather than widening a sheet review implicitly.

Existing typed project/document/sheet field bindings retain their values independently of cell geometry. Custom sheet-entry schemas and unmatched-value mapping need their own ownership/preservation contract before implementation. Unsaved authoring bodies never enter this review. No persistence schema change is needed; internal proposals, bridge DTOs and authoritative data remain separate. Large-project review memory and rendering budgets need measurement before any capacity claim or cache is introduced.
