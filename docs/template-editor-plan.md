# Drawing-template library and editor

The bounded editor, immutable saving, project bundles, saved assignments, structured table manipulation, text/variables, artwork and portable pictures are implemented. This document defines the complete interaction contract, including remaining extensions. See the [capability checklist](implementation-checklist.md) for exact status and [roadmap R2](roadmap.md#ordered-work) for delivery order. Earlier slice evidence is retained in the [implementation history](implementation-history.md#consolidated-template-libraryeditor).

## 1. Saving and project use

Save revision publishes a complete immutable family to `drawing-templates.json` in native application configuration storage. Failed publication retains the draft/history/checkpoint. It never changes project sheet pins/defaults. Add saved revision to project is a separate undoable import of a clean published revision; it does not assign a sheet. Projects bundle exact bodies and reopen offline.

Add sheet/New sheet, existing-sheet reassignment and project creation defaults now share a saved-template chooser without opening an authoring draft. It shows exact definition/revision/variant, paper/orientation, source and an expandable saved-layout preview with explicit field placeholders. New sheets and reassignment import their selected immutable body in the closed sheet proposal; default changes import selected bodies with metadata/defaults in one project transaction. See [ADR 0088](decisions/0088-shared-saved-template-choices.md), extending [ADR 0068](decisions/0068-library-templates-in-sheet-creation.md).

Saved-template selection, definition copying and selected-sheet revision review are implemented. Document-default adoption and typed custom sheet-field mapping are implemented; see [ADR 0091](decisions/0091-document-defaults-and-sheet-entry-values.md). The contract is:

- Show name, exact revision/variant, paper/orientation, preview and source/availability. Disambiguate same-name revisions; UUID order is not publication order. Existing legacy assignments remain visible without becoming eligible new assignments.
- Browsing/cancelling never imports, publishes, dirties or changes redo. Capture the project revision, destination and exact chosen body. Apply imports and assigns atomically; Undo restores pin/inheritance intent, paper and newly imported bodies together.
- Preserve sheet ID, number/title, source placement/geometry and electrical state. Show layout/overflow/list coverage diagnostics. Creation-default changes affect future sheets only.
- Show the exact published pin and draft/saved state. Duplicate opens a clean family as an unsaved independent definition. Save as new publishes current content under a fresh definition and retains exact history after success. Variant/layout-local identities and semantic field bindings are copied; failures preserve the source draft/history. See [ADR 0089](decisions/0089-template-definition-copies.md). Explicit library reload recovers observed write conflicts without discarding input/history.
- Revision review lists project sheets with owner documents, exact current pins and inherited/explicit assignments. Select sheets, an exact same-definition revision and explicit target variants where identities are missing. Current/proposed live layouts and list coverage precede one atomic import+adoption edit. Individual inherited-sheet updates become explicit pins; reviewed document updates include every inheritor and retain inheritance. Unselected overrides/documents and project creation defaults stay pinned. Existing typed field values survive independently of cell geometry. Document defaults and custom fields use an atomic assignment/value snapshot; unmatched values are retained for review. Never map by cell position or adopt a recommendation automatically. See [ADR 0090](decisions/0090-reviewed-template-revision-adoption.md).

### User workflow and separation

Library ribbon → Drawing templates opens the template library and its dedicated editor view. The target catalogue supports name, role, paper family/size and exact revision. Duplicate and Save as new are available; archive and standalone export/import remain extensions. Future reusable title blocks belong within this workflow rather than a separate drawing tool.

A template editor is a distinct workspace kind, with its own document controller, validation, dirty state and undo/redo. It can open without an electrical project and must not create project sheets, electrical objects or hidden source views. Its preview uses the definition's own paper directly; creating a template does not require assigning another template to its editor. Selecting a template view activates its contextual ribbon and properties; returning to a project sheet restores the drawing tools. Library edits do not enter project undo. Initial switching/close guards protect unfinished tools and unsaved template drafts rather than silently discarding or retargeting them.

New sheet creation offers saved templates and saved size/orientation variants only. Show a thumbnail, template/revision, role, paper dimensions and border summary; collect drawing number/title, owner and permitted sheet-owned entries. A schematic still creates its source view atomically with the sheet. New-sheet creation contains no cell/table editor, paper-size editor or margin editor. Sheet properties allow reassignment to another saved template and editing of sheet values/placement; they do not secretly create a modified template.

Project Properties retains per-role defaults, now pinned references to saved templates/variants. Changing a default affects future sheets. Reassigning existing pages is a separate reviewed project command, with preview, compatibility/value-mapping diagnostics and exact undo. Editing a saved library revision never updates consuming projects automatically.

## 2. Editor view, contextual ribbon and properties

Keep the existing shell bounds, pane scrolling and shared controls. The editor uses paper coordinates and sample data, independently of the active project canvas.

| Surface | Interaction contract (including remaining extensions) |
| --- | --- |
| Left pane | Template/variant, title blocks, tables, cells, content regions and guides; stable selection identities. |
| Main view | Editable paper preview with border, anchoring guides, title blocks and content regions; zoom/pan/fit and exact numeric editing. |
| Right properties | Full properties for the template or selection. With no selection, show template properties. Right-click → Properties targets the same inspector. |
| Contextual ribbon | File and Libraries remain available; the active template view adds/activates a Template ribbon. Returning to a project sheet restores its drawing context. Keep the ribbon height fixed as its groups change. |
| Preview | Switch between placeholders and explicit sample project/document/sheet data; display missing values, overflow and role/layout diagnostics. |

Target ribbon groups:

- **Insert:** margin border, table, image and text. Insert Table asks only for row/column counts before placement.
- **Draw:** line/polyline, rectangle, circle and ellipse, using shared start/finish tool behaviour.
- **Selection tools:** Split/Merge and applicable arrangement operations in a fixed-height contextual group.
- **Lifecycle/navigation:** existing New/Open/Save/Undo/Redo/Close/Fit remain available without requiring Properties/Artwork buttons for routine inspection.

Paper/template settings appear automatically with nothing selected. ISO A/US presets, orientation and general margin are the normal controls; custom dimensions and individual margins belong under Advanced. Property selection and field transactions must be integrated before removing the current explicit Apply/Revert guards. Numeric artwork-management remains an explicitly staged fallback; routine artwork/cell inspection is contextual.

Register eligible operations centrally for ribbon, menus, context menus, keyboard and command search. Reuse protected text/IME behavior and explicit default/unbound key policies. Context is the captured template session/revision and selection; a delayed action cannot target the project document or another template tab. Shared controls remain keyboard accessible without an action for every possible property value.

Template properties include name/description/tags, supported roles, identity/revision/source, paper preset and dimensions, orientation, border profile/binding edge/margins, default text/border appearance, block references and anchors, field definitions and generated-content regions. Selection exposes the full applicable table/cell/region properties. Mixed selection uses the existing union/applicability approach: edit applicable properties together, skip inapplicable pairs and reject invalid/read-only changes coherently. Multi-element drags/resizes are one undo operation.

## 3. Paper sizes and border profiles

Keep paper dimensions separate from drawing-border/margin rules and printer hardware limits. Size alone does not select every layout convention. Standards profiles carry designation, edition/amendment information, supported formats/orientations, binding allowances, border rules and verification provenance.

Initial size catalogue target, written short edge × long edge with orientation selected separately:

| Family | Presets |
| --- | --- |
| ISO A | A0 841 × 1189 mm; A1 594 × 841 mm; A2 420 × 594 mm; A3 297 × 420 mm; A4 210 × 297 mm. |
| ANSI | A 8.5 × 11 in; B 11 × 17 in; C 17 × 22 in; D 22 × 34 in; E 34 × 44 in. |
| Custom | Exact dimensions entered and saved in the template editor. |

Use ISO 216 for the paper-size catalogue, ISO 5457 for drawing-sheet layout profiles, ASME Y14.1 for the ANSI/ASME drawing-format family, and ISO 7200 as a reference for title-block field semantics. Their publisher descriptions establish these scopes: [ISO 216:2007](https://www.iso.org/standard/36631.html), [ISO 5457:1999](https://committee.iso.org/standard/29017.html), [ASME Y14.1-2020](https://www.asme.org/codes-standards/find-codes-standards/drawing-sheet-size-and-format), [ISO 7200:2004](https://www.iso.org/standard/35446.html).

Exact numeric margin/border tables, format exceptions and amendments must be verified against the selected normative edition during implementation. The public catalogue pages do not provide those complete tables. Do not invent a universal ANSI margin, infer compliance from paper size, or label today's three prototype frames as standard-compliant. Customising a standards profile preserves its source/provenance and labels the result Custom/modified.

Store exact integer micrometres; an inch is exactly 25,400 µm. Offer millimetre/inch display without repeated floating-point conversion of saved geometry. Orientation changes oriented dimensions and recomputes anchored layout according to explicit rules. Binding-edge policy is visible and deterministic. Oversized blocks produce diagnostics instead of shrinking or moving schematic content. New sheet creation filters/selects saved size variants; an unavailable size is created and saved in the library first.

## 4. Structured title-block/table editing

A title block is a retained structured block, not independent loose line segments. Provide row/column counts, different subdivisions per row, exact dimensions and drag handles. Support literal multiline contents, captions, variable bindings, sheet-entry fields, padding, horizontal/vertical alignment, fonts/text heights, borders and shared formatting. All text is multiline-capable from creation.

Plan a table extent with stable rectangular cell IDs and integer cell bounds. Validate positive sizes, containment and a complete nonoverlapping partition of the table. This permits unequal columns per row and rectangular merged cells without forcing users to draw a fine global grid. Shared borders are derived once from the partition, avoiding doubled strokes. Expose logical rows/columns as editing operations over the structure.

Split is available for a selected single cell or contiguous column of cells with matching left/right edges, using subdivision counts only and one atomic edit. Merge is available only for a rectangular selected cell union, with deterministic survivor identity and a content decision only when needed. Targets come from selection, not redundant table/cell pickers. Row/column resizing adjusts the coherent partition, including spans, or rejects an ambiguous proposal. It never leaves disconnected line segments. Define deterministic stable-ID/field-mapping rules for split/merge/delete before implementing them; do not tie sheet values to cell positions or displayed captions.

Cell contents are typed literals, field references, sheet-entry fields or simple literal/field runs. Variables are grouped by project, logical document, sheet and derived output context. Company/contact values come from portable project metadata copied from profiles, not the opening user's machine. Drawn/checked/approved responsibilities remain distinct from engineer/contact. Unknown/missing bindings remain visible diagnostics. Arbitrary executable formulas are outside the first release.

Sheet-entry declarations now support stable semantic field identity, label, text/integer/boolean type, optional default and required status. The paper inspector authors these schemas and shared variable pickers bind cells/free text. Sheets and paper edits sheet-owned overrides and shows missing required/unmatched values. Adoption validates required target values and explicit identity-based copies/literals/default resets before Apply. Values live on sheets; reusable template definitions contain structure/bindings. Two cells may intentionally reference one field. Adoption maps by field identity and preserves unmatched user values for review, including when cells are removed or merged.

Text wrapping and overflow are explicit policies. Mark clipped/overflowing text and retain complete values. Font shrinking requires an explicit choice. Template appearance supports explicit overrides and declared inheritance; the editor uses labelled sample project values when previewing inherited styles, never accidental active-project or personal state.

## 5. Template composition and generated content

Separate a reusable title-block definition from the complete sheet template. A saved sheet-template revision pins paper/variant settings, border/guide structure, title-block revision references and anchors, style intent, field schemas and content-region definitions. Referenced blocks/assets are immutable and bundled transitively; resolving an external latest revision at render time is forbidden.

Tables owned by a template draft can be edited locally. Editing a linked shared title block requires an explicit local copy or its own library editor/revision; saving a template must never rewrite the shared published block.

Use explicit named regions for schematic content, cover information and drawing lists. The current shortcut of taking everything above a fixed footer is insufficient once blocks are freely positioned. Reuse the same deterministic layout projection for editor preview, actual sheets and future output. Template geometry remains in paper units; source view geometry and placement remain separate.

Drawing-list definitions configure columns, widths, row sizing, header and overflow/pagination rules. Entries still derive from real sheet numbers/titles/stable targets. Template adoption or paper/style changes recalculate capacities and show uncovered entries before Apply. Automatic list-page creation and output-set pagination remain separate explicit project operations; saving a library template cannot silently add/remove project sheets.

## 6. Saved revisions, portability and boundaries

Definitions have stable lineage identity; saved revisions are immutable. Drafts have their own session/history and never appear in assignment pickers. Save validates and stores a revision; first-save templates become available for selection. Later saves keep earlier bodies and project references. Save as/Duplicate creates a new definition, with explicit identity mapping. Archive hides a definition from normal new-assignment lists while retaining referenced revisions.

Sheet assignment resolves an exact saved template/variant and bundles the complete required body into the project. A project reopens/render offline without the originating library path. Existing saved project-bundled templates remain usable if the library is missing. Missing/corrupt referenced bodies fail visibly; there is no silent fallback to the standard frame. Recommendations/default selections and project adoption are distinct actions. Known-use discovery is advisory, with coverage/freshness, not proof of global absence.

Library writes stay outside project undo and use validated versioned storage, staged saves and cooperating-writer coordination. Failed saves retain drafts/history; never silently overwrite external changes or steal locks. Project assignments/adoption use ordinary validated commands and exact inverses. Do not store template bodies inside electrical subsystem revisions.

Preserve the headless dependency direction. Domain owns identities, paper profiles, table partitions and layout validation; future field schemas extend that boundary. Application owns independent editor sessions, commands, preview/adoption and history. Adapters own library/project DTOs, migration, assets and durable saves. Bridge DTOs remain separate, using strings for exact values/identities. The UI owns transient selection, handles and preview presentation. Extend workspace/action targeting with a distinct template-editor session and revision; do not route a template operation by pretending its draft is an electrical project or drawing view. Route Save, Undo/Redo and Close to the captured editor kind and protect all dirty editor sessions on Quit. Keep the headless template-layout resolver and its explicit binding/style context shared by template preview and actual sheet projection. Start with canonical versioned library files consistent with current Git-friendly storage; a future SQLite index may be a derived cache, not a second authority. Add concrete modules as features land, without a plugin framework.

## 7. Preservation and migration

Saved-reference assignments and deterministic legacy capture are implemented. Upgrades retain every distinct existing paper/margin/frame combination as bundled bodies, including unused defaults, shared/unplaced views and explicit equal-valued overrides. They preserve electrical/source geometry, sheet IDs/numbers/titles/order and placement. No random IDs, load-time library writes or guessed standards corrections are allowed.

Tiny or unusual previously valid layouts retain faithful rendering and diagnostics; stricter new-authoring rules cannot silently reject or restyle them. Require an explicitly repaired saved revision before new assignment where needed. Adoption preserves user values by semantic field identity and leaves source drawing geometry unchanged. See [ADRs 0039](decisions/0039-project-template-bundles-and-legacy-capture.md) and [0040](decisions/0040-saved-template-assignments-and-inherited-variants.md).

## 8. Remaining authoring extensions

Alongside the project-use work in R2, retain these requirements: whole-table insertion/removal; independent visible-border intent versus margin guides; reusable title-block revisions; richer field types and cross-definition mapping; general block anchors/content regions; explicit sample-data preview; generated-list formatting; font/asset diagnostics and standards-profile verification. Split/merge, spans, row-specific layout, drag handles, shared text formatting and portable pictures are already delivered and must not be tracked as future foundations.

Pictures currently use shared insertion/property dialogs and existing drag movement; click-to-place and advanced transforms remain extensions. Caption/content are separate channels of the same base text attributes; standalone text remains one block. Whole-table and range formatting must preserve exact inheritance/override intent.

## 9. Acceptance and local verification

- Create/save/reopen a template, edit differing row subdivisions and multiline literal/variable cells, then use it through project creation/defaults without changing other projects. Verified standards profiles require their own edition-labelled numeric fixtures.
- Assignment choices contain saved bodies only. Unsaved draft changes never leak into sheets/pickers. Same-name revisions, missing external libraries, cancellation, conflicts and stale proposals preserve the project and redo.
- Switch sheet/template/symbol tabs with correct ribbon/inspector/history. Pending invalid fields and delayed responses retain their original editor. Sample-data edits, once implemented, cannot change an electrical project.
- Resize/split/merge/spans reject invalid partitions and undo exact cell IDs/geometry/bindings. Reusable-block/adoption extensions must additionally preserve field values, transitive bodies and unaffected pins.
- Upgrade legacy custom/tiny layouts and equal-valued overrides, reopen offline, and verify exact identities/geometry/appearance. Preserve independent project/template/library schema contracts rather than advertising one universal version.
- Measure deterministic cell-count growth and reuse across sheets before setting layout/cache/memory budgets. PDF/font parity and Linux/Windows acceptance remain separate checks.

Use the [verification profiles](testing-strategy.md#local-check-profiles) for implementation. Detailed historical table/preview/margin/text decisions are in [ADRs 0042](decisions/0042-structured-template-table-edits.md), [0043](decisions/0043-direct-template-table-interaction.md), [0044](decisions/0044-template-margin-controls-and-snapping.md), [0045](decisions/0045-template-artwork-and-variable-text.md) and [0060](decisions/0060-cell-text-layout-and-justification.md).
