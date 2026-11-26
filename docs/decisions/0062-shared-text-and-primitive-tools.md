# 0062 — Shared text attributes, content editing and primitive gestures

Status: implemented; verification results are recorded in the implementation checklist.

## Decision

Every graphical text surface uses the same base attributes: font family, physical glyph height, bold, italic, colour, horizontal alignment and vertical alignment. Table captions and contents are two channels of that same contract, not separate implementations. Standalone sheet/template text remains a single content block; no caption field is added to it.

`FontProperties` and `FontPalette` own the shared attribute controls, including exact colour entry and its native picker. Template cell/default adapters, standalone template artwork, drawing defaults and schematic union properties all use this module. Adapters map the same attributes to their actual fields and commit boundaries. Schematic edits preserve object → view → named style → project inheritance, explicit false/equal-valued overrides, mixed applicability and exact property-state undo. Template artwork retains explicit base font/height/colour and sparse emphasis/alignment. Cell captions/contents retain their separate overrides over template defaults and their bounded block-layout rules.

`TextContentEditor` owns literal/typed-run text entry, native multiline input, variable insertion, caret/selection, IME and preservation of unchanged run boundaries. `TemplateRuns` is a small adapter. Schematic annotation insertion/properties and cell captions use its literal mode, so a literal `{{project.title}}` remains literal. Template cell contents and standalone template text use typed variable runs through the same component. A shared editor does not silently grant a new field-binding scope to schematic annotations. Font-family and metadata fields remain ordinary input controls rather than graphical text content.

`textAppearance` owns font SVG attributes for sheets, artwork and cell text. Free text aligns its first/middle/last line baseline around its explicit anchor; bounded cells position their block within the existing inset and retain clipping/overflow diagnostics. Rendered glyph bounds stay separate from exact stored anchors and retained legacy extent hints. The renderer retains explicit SVG text anchor coordinates and includes shifted multiline semantics in hit/selection bounds.

## Drawing ownership

`TwoPointTool` owns click–click versus drag recognition, the screen-space drag threshold, pointer capture/release, out-of-surface cancellation and gesture lifetime. Both template artwork and schematic line/rectangle insertion use it. The old template-specific two-point creation branch is removed. Text placement, whole-object movement and multi-point paths remain different operations; they must not regain copies of the line/rectangle gesture implementation.

`GraphicPrimitive` owns checked line/rectangle vertex construction in the headless domain. Signed coordinates remain exact, including reversed endpoints and i64 extremes; geometry never infers electrical connectivity. Template adapters enforce paper bounds and retain their native shape representation. Schematic lines/rectangles use exact whole polylines, including the rectangle's closing vertex, with existing graphical stroke presets, snapped source-view coordinates and one undo transaction. Ellipses reuse the common gesture in templates; a schematic ellipse carrier is not introduced by this slice.

Preview/commit adapters retain their original revision and use the existing closed Rust proposal tokens. Sheet primitives reuse the path draft/commit controller for authoritative ownership, snapping, invalidation, presets and normal application commands. A final invalid release cancels rather than committing an earlier valid preview. Text editing retains invalid field text for correction, as a separate input transaction. Shared gestures do not bypass core validation, native/browser input sequencing or pinned/route ownership rules.

## Persistence and compatibility

Shared `TextFormat` stores sparse bold/italic and compact typed alignment values. Persistence DTOs and bridge DTOs remain distinct and use validated strings for alignment. Legacy absent attributes resolve to normal/upright/left/top. Default-valued explicit overrides remain explicit.

Projects with these new attributes use schema v16; projects without them continue to emit the existing feature-appropriate v13/v14/v15 representation. Standalone template artwork using them emits variant v8; old variants retain their prior canonical representation. Older project/variant versions reject the new format payload. Existing published library bodies and project pins are not rewritten or adopted when an editor opens or saves a new revision.

## Extension rule

A new visual editor supplies coordinate mapping, its style/content adapter, applicable variable bindings and guarded preview/commit commands. It reuses the shared content editor, attribute palette, font renderer and primitive gesture/geometry modules. Editor-specific storage carriers and electrical restrictions remain explicit adapters; do not copy drawing or text controls into a new editor. Extend a shared attribute through core validation, DTO/storage versioning, controls, rendering and cross-editor verification together.

## Verification

Regressions cover seven-attribute sheet text, template artwork/cell parity, literal versus typed variables, inheritance/reset/equal-valued overrides, invalid compound edits, exact save/reopen and undo, old-version rejection, retained published bytes, reversed line/rectangle geometry, delayed final previews, cancellation and unchanged electrical topology. Existing template text, table, shape, camera, snapping, selection and native host checks remain required. Browser checks are not native interaction validation on Windows/Linux.
