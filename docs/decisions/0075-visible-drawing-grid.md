# 0075: Drawing grid display and snapping preferences

Date: 2026-11-11

Status: Accepted

The drawing-sheet footer exposes a grid visibility toggle. Holding it for 500 ms opens settings without also toggling visibility. Right-click, Shift+F10, the Edit menu and command search provide settings access. Pointer movement, cancellation, leaving the button and focus loss cancel a pending hold.

Visibility and grid snapping are independent preferences. Settings include positive exact spacing and dots/lines. The default remains 5 mm at drawing origin (0, 0), matching the previous snap constant. Preferences live in local workspace storage, with validation and session-only fallback when storage is unavailable. They do not dirty the project, enter undo history, or change persistence schemas.

One shared preference source supplies the SVG overlay and captured pointer proposals. Rendering uses drawing coordinates, including placed/scaled sheets. It preserves screen-sized marks and thins dense grids by powers of five; the underlying snap spacing remains unchanged. The overlay ignores pointer hits and is repainted independently of current drawing/tool previews.

The bridge receives exact spacing as a string, validates it against positive u32 micrometres, then uses the existing headless deterministic snap query. Move, text/symbol placement, primitives, paths and intermediate wire bends share these settings. Terminal/endpoint/midpoint priority remains unchanged; grid coincidence never creates electrical connectivity. Numeric input and Alt suppression retain precedence. Wire segment dragging uses the same query on its perpendicular coordinate while preserving connector endpoints. Closed proposals commit their retained geometry without another grid query.

This first surface applied to project drawing sheets; [decision 0076](0076-shared-editor-grid-contexts.md) now integrates template and symbol definitions through shared modules and explicit editor-local contexts. Configurable grid origins, rectangular grids, per-view profiles and printing/exporting a grid remain separate scope.
