# Shared contextual editor contract

The common shell, contextual selection/inspection, captured field completion, compact commands and frontend ownership work are implemented. This document defines extension rules, not another delivery queue. See the [layout record](ui-layout-tasklist.md), [capability checklist](implementation-checklist.md) and [roadmap](roadmap.md).

## User workflow

Use one shared bottom pill row and anchored shell overlays for real sheet, template and symbol editors. The real canvas spans the work area behind them; collapsing panes reveals canvas without resizing the SVG. Active sheet tool parameters use bounded non-modal on-canvas panels, with no idle top strip. Explicit Fit reserves the unobscured area. See [ADR 0130](decisions/0130-full-canvas-and-floating-tool-panels.md). Selection drives explorer, inspector, tool eligibility and status. Blank canvas shows the appropriate document/template context. Right-click Properties and explorer selection target the same inspector rather than a parallel edit flow.

Cells have explicit full-interior hit areas, consistent with paint order, so background artwork cannot steal table selection. Single/range/whole-table selections expose applicable operations. Split/Merge derive targets from selection; counts or content policy belong in the final review. Unsupported operations remain unavailable.

## Shared ownership and fields

- One controller owns contextual selection in each editor. Reconcile it after deletion, undo and reload; names/path indices are not stable identity.
- The shell owns pane headers, collapse state, bounds and tab presentation. Editor adapters supply content/status/coordinates, lifecycle guards and real command contexts. Hidden canvases cannot overwrite active status or selection.
- Shared Content/Appearance/Geometry/Object sections expose applicable controls; cells retain specialized Layout. Expansion and same-selection scroll are transient preferences. Long/error values never resize workspace boundaries unexpectedly.
- Field completion shares typing/composition, Enter/Tab/blur, choice, Escape/revert and focus recovery. Multiline text uses Ctrl/Cmd+Enter for completion. Explicit structural/catalog operations retain Apply/Revert rather than being silently completed.
- Sheet completion retains one captured selection/revision proposal and validates the compound batch atomically. Invalid/stale drafts remain attached to their context, with exact input/errors. Switching selection/editor completes valid fields through the same path; it cannot re-query a different target or partially commit.
- The pointer that completes a field selects its destination; it does not also begin a drag. In-flight tools, pending invalid fields and staged edits protect navigation and native lifecycle. Raw input/crash recovery is not implemented.

See [ADRs 0063](decisions/0063-shared-editor-pane-host.md), [0064](decisions/0064-consistent-inspector-sections.md) and [0065](decisions/0065-captured-sheet-inspector-proposals.md).

## Shared text, appearance and artwork

`FontProperties`/`FontPalette` and shared appearance controls expose family, exact height, bold, italic, colour and horizontal/vertical alignment. Caption/content are two channels of this base set; standalone text remains one block. Owner adapters preserve validation, inheritance/reset and commit/history semantics.

`TextContentEditor` owns literal/typed-variable entry; `TemplateRuns` adapts template content. Literal schematic text never silently becomes a binding. Shared text rendering supplies font attributes; cell block layout remains caption-aware while free text uses an explicit paragraph anchor.

Line/rectangle tools reuse `TwoPointTool` and `GraphicPrimitive` through coordinate/command adapters. Placement tools use the shared captured preview queue; accepted clicks and final release coordinates must survive coalescing. Shared grid contexts relate visible spacing to snap rules; numeric and Alt bypass remain consistent. Extend common modules when adding behavior rather than copying the tool into an editor.

Portable PNG/JPEG/SVG pictures share browsing/property controls, asset handling and rendering across sheets, template artwork and cells. Initial insertion reviews a dialog then uses existing drag movement; click-to-place/advanced transforms remain extensions. New picture cells replace text, with Use text instead as an explicit undoable switch; legacy mixed cells retain their data until resolved.

Template table Layout edits row-specific partitions; numeric Resize remains separately available. Text formatting works for single/range/whole-table selection while content editing requires a single cell. Caption flow, separators, justification and exact units share controls/rendering between placeholder preview and real sheets.

See [ADRs 0062](decisions/0062-shared-text-and-primitive-tools.md), [0057](decisions/0057-row-specific-table-layout.md), [0059](decisions/0059-image-formats-and-exclusive-cells.md) and [0060](decisions/0060-cell-text-layout-and-justification.md).

## Commands and extension boundaries

Selection/Insert/Draw/Arrange/context/View tracks use common layout tokens and fixed ribbon height. History/lifecycle and occasional management operations use shared access/secondary menus. The explorer opens sheets; the central strip lists open editors. Registry availability and effective shortcuts drive every action surface.

Future pinout/part/footprint editors must provide real content, commands, coordinate/style adapters and guarded sessions before joining this shell. A shared control is not a shared authority: electrical and drawing ownership remain explicit. General multi-point tool/transform consolidation should follow actual consumers. Visible border intent, reusable blocks/custom fields and richer artwork remain contract-driven extensions in the [roadmap](roadmap.md#follow-through-within-established-editors).

Drawing Arrange now has a complete group dropdown and saved workspace pins without changing its reserved width. Pin, order and reset controls preserve pending fields; actual commands retain captured targets and their completion policy. Top-level menu headings preserve drafts until a command is chosen. Other editor groups retain their existing layout. See [ADR 0115](decisions/0115-drawing-arrange-ribbon-pins.md).

Electrical and Review add nine groups of existing registered commands with the same saved pin/dropdown controls. A shared wider group option keeps engineering captions readable at minimum workspace width. Stable ribbon IDs preserve Template/Symbol activation, and returning to the sheet restores its previous ribbon choice. Existing Drawing/definition-editor tracks retain their geometry. See [ADR 0116](decisions/0116-electrical-and-review-ribbons.md).

## Verification gates

Protect artwork → cell → artwork → blank transitions, overlap/hit priority, range/right-click/explorer equivalence, Escape, invalid fields, IME, atomic undo, delayed replies and stale/closed targets. Verify fixed pane/ribbon bounds, collapsed/narrow layouts, camera/selection restoration and actual saved geometry with real Rust state. See [testing strategy](testing-strategy.md); Chromium checks do not prove native input/font/output parity.
