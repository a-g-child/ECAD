# 0130 — Full canvas and floating tool panels

Date: 2026-11-21

Status: accepted

## Decision

The real sheet/template/symbol canvas fills the application work area between
the menu and status bars, extending beneath the ribbon, explorer, inspector and
bottom editor pills. Remove the center card boundary and idle tool strip. Keep
one retained editor host and the existing anchored pane widths/collapse state;
this changes layout ownership from adjacent grid cells to shared overlay layers.
It supersedes the non-overlapping canvas tracks in ADRs 0063/0128/0129.

Panels intercept their own pointer input. Exposed gaps belong to the real drawing
canvas. The pill-strip background passes input through; pills and overflow keep
their own controls. Collapsing a pane reveals more of the existing canvas rather
than resizing its SVG or refitting the camera. No document geometry changes.

Adapt the existing sheet tool controls into titled, bounded, non-modal floating
panels within the uncovered central area. Text insertion focuses the existing
multiline field in Place text; retain coordinates, Apply/Cancel, protected IME,
Ctrl/Cmd+Enter, preview queue/session/revision tokens and exact commit/undo.
The same host presents movement, arrangement, path, symbol and wire parameters.
No duplicate tool state, new command implementation, implicit completion or
modal focus trap is introduced. Existing symbol dialogs and template inline
text retain their owners; template text placement is bounded to the visible
canvas region. Tools are anchored, not freely draggable or detached windows.

Explicit Fit projects content into the uncovered rectangle between ribbon,
panes and pills while retaining the full SVG aspect. Shared camera maths serves
sheet/template/symbol Fit and leaves document geometry untouched. Numeric
coordinates and hit testing still use the actual SVG screen transform. Ordinary
pane visibility changes do not rewrite retained cameras. Read-only previews
outside the workspace retain their original fitting behavior.

The shared host decorates tool mounts only; its observer does not watch
high-frequency SVG preview mutations. Layout tokens still own ribbon/pane/tab
sizes. Menus and structural reviews keep their existing native dialog layers.

## Verification and revisit conditions

Pure camera tests verify portrait/landscape containment and centering at narrow,
large and asymmetrically collapsed layouts, plus unmounted fallback. Browser
regressions cover overlay bounds/hit priority, text focus/preview/commit/cancel,
exact undo, Fit and invariant canvas size. Update former pane-expansion tests to
check revealed space rather than resized SVGs. Record actual execution and
sandbox limits in the capability checklist; added tests are not executed evidence.

Revisit placement/persistence and focus contracts before making panels draggable,
resizable or detached. Add further occlusion policy explicitly if transient
reports/tool windows need to participate in Fit, rather than silently changing
camera state on every overlay update.
