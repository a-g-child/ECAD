# 0119: Canonical File menu and visible command search

Status: accepted for the next bounded UI2 consolidation.

## Decision

Remove the duplicate File ribbon. The shared File menu owns New project, Open, Save, project properties, new sheet requests and company/contact profiles. New project is added to that menu using its existing registered action. Quick access retains Open/Save/Undo/Redo, and existing native/browser input and lifecycle validation remain unchanged.

Every useful former File-ribbon command retains an actual home: project lifecycle/metadata/profiles in File, cables in Electrical, reports in Review, drawing defaults/sheets in Drawing More and Edit, and command search on the ribbon tab row and View. No project operation, revision, capture, chooser or save policy is reimplemented. The registry inventory remains 129; project/body/library versions remain 31/9/7.

The ribbon tab row now has a labelled Search commands button, a distinct search icon and its effective registry shortcut. It uses the existing command-palette action in drawing and definition editors. This replaces the permanent scroll-instruction banner and removes the inactive Git placeholder with the deleted File ribbon. Git remains future scope; no working Git action was removed. Ribbon metadata no longer needs planned-command placeholders.

## Workspace and input

Drawing is the first ribbon tab. ArrowLeft/Right and Home/End operate on the remaining visible tabs; definition activation and sheet-ribbon restoration continue to resolve stable IDs. The 96 px ribbon, group widths, editor tracks, panes and camera are unchanged. Search remains visible at 960 px width, including alongside contextual definition tabs.

Opening File or Search commands preserves pending sheet fields. Actual File operations retain their existing explicit completion, unsaved-change, captured-revision and cancellation behavior. Search preserves the original targets/revision. Quick access remains independent of which ribbon is active. Shared menu/ribbon definitions keep search locations aligned with the actual surfaces.

Tests now use the real File menu for metadata/profiles/New, the visible search button for definition entry and shared Quick access for history. The old File-tab route is deliberately removed rather than retained as a hidden compatibility surface.

## Follow through

Broader semantic icons/pins across definition editors, context/ownership actions and missing engineering workflows remain in the [UI integration plan](../ui-integration-plan.md). This slice does not implement Git, multi-project desktop sessions, OS-menu parity or a new save flow.
