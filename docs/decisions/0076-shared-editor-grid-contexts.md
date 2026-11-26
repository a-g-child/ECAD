# 0076: Shared grids across visual editor contexts

Date: 2026-11-11

Status: Accepted

Every registered visual editor surface declares an explicit grid context: stable preference identity, label, default spacing and default snapping state. The shell activates that context with the surface. One footer control, validated preference store and SVG renderer serve sheet, template and symbol editors. Future visual editors register a context and attach the shared renderer/pointer adapter rather than copying grid behavior.

Settings persist independently by editor kind. Existing sheet preferences retain their original storage key and 5 mm defaults. Template and symbol definitions start with a visible 1 mm grid and grid snapping disabled, preserving their existing pointer behavior until enabled. Settings dialogs retain their originating context while open. Geometry uses each editor's local origin (0, 0), independently of paper/view placement; configurable origins and per-document profiles remain separate scope.

Rendering takes an explicit context and editor-local viewport/paper bounds. It does not use whichever editor happens to be active. Repaint only the overlay on preference/camera changes, preserve live proposals, ignore pointer hit tests, and exclude the symbol grid from Fit bounds to prevent repeated growth. Template grids sit behind artwork and table handles.

Definition-editor pointer points carry their original grid spacing, inclusive screen-derived document tolerance and Alt state. Shared Rust preview preprocessing resolves these policies through the same `DrawingGrid::nearest` integer arithmetic used by sheet queries, then each editor validates its complete candidate through its existing preview/commit boundary. No additional asynchronous query or second commit stage is introduced. Numeric edits omit pointer policies and remain exact.

Whole-path movement snaps one reference and translates every vertex by the same checked offset. Vertex editing preserves closed endpoints; text anchors retain their tiny extent hint. Template table movement and outer-edge resizing use the same grid arithmetic when no margin snap wins. Interior table partition boundaries retain their existing structural contract. Invalid policies or checked-coordinate overflow invalidate the preview before it can commit. Commit consumes the closed proposal without reading current grid preferences again.

The existing grid action identities remain stable and now work in definition contexts through the shared dispatcher, with revision, input/repeat and unfinished-operation guards intact. Preferences and rendering do not modify documents, published bodies, undo histories or persistence schemas.
