# ŒCAD user interface design specification

Line-style selectors share Solid, Dashed, Dotted and Dash-dot choices across sheet, symbol and template Appearance controls. Sheet properties also offer Use default to remove the local override. Selections retain explicit Solid intent; pattern choices use the existing captured property transaction and completion rules. Invisible picking paths remain continuous through dash gaps.

Use this specification when introducing or changing a desktop surface. It describes the target design. The [implementation checklist](implementation-checklist.md) records what users can do today.

## Workbench

Keep the drawing dominant. An engineer should be able to locate a sheet, recognise a tool, perform an edit and inspect its effects while keeping the sheet in view. Use familiar desktop CAD conventions, compact controls and consistent command locations across editors.

| Region | Design contract |
| --- | --- |
| Application header | Keep identity, file and application menus, quick save/undo/redo, document identification and global command search accessible in a compact header. |
| Command ribbon | Retain Drawing, Electrical, Library and Review, with contextual groups. Pair recognisable SVGs with short labels. Separate groups subtly, align icon tracks, give common tools visual priority and put secondary actions in compact dropdowns. Expose descriptions and effective shortcuts through tooltips. Support a tab-only collapsed state. |
| Project browser | Use a resizable, collapsible tree for projects, documents, sheets, assemblies, subsystems, devices, cables, harnesses, reports and supported resources. Use consistent indentation, compact rows, meaningful icons and a restrained selected surface. |
| Drawing workspace | Give the canvas the available window, with clear sheet edges, bottom document tabs and consistent pan, zoom and selection. Keep controls close to the operation. Paper, grid, authored colours and schematic typography have drawing-specific owners. Retain independent background and grid settings. |
| Properties | Use a resizable, collapsible context inspector. Arrange labels and values in aligned rows with relevant collapsible sections. Distinguish editable values, read-only data and mixed values. Support shared multi-object edits. |
| Status | Show the operation, selection, coordinates when meaningful, zoom, units, grid, snap and validation state. Keep routine feedback quiet and errors readable. |

## Shared visual language

Use semantic roles from the [interface theme contract](interface-themes.md). The default dark palette uses these starting values. Light mode supplies its own contrast pairs. Keep existing palette and density choices available through Appearance.

| Role | Dark target | Role | Dark target |
| --- | --- | --- | --- |
| Application | `#181A1D` | Panel | `#202327` |
| Raised surface and input | `#292D32` | Drawing surround | `#30343A` |
| Hover | `#343940` | Border | `#353A40` |
| Primary text | `#E1E4E8` | Secondary text | `#A5ACB5` |
| Disabled | `#737A83` | Accent | `#5BA4E5` |
| Selection | `#304658` | Success / connectivity | `#79B98A` |
| Warning / annotation | `#D9AD60` | Error / destructive action | `#DF7474` |

Use surfaces to separate regions. Reserve borders for controls, resize boundaries, section breaks, table headings and dialogs. The existing radial drawing surround and paper shadow identify the sheet. Keep ordinary inspector sections flat.

Use a system sans-serif face, with Inter as an alternative. Start at 13 px for interface text, 11–12 px for labels, metadata and ribbon captions, 13–14 px for pane headings, 15–16 px for dialog headings and 16–18 px for workspace headings. Use regular, medium and semibold weights. Use tabular numerals for comparable engineering values.

Use a 4 px spacing increment. Target 28 px buttons and fields, 24–28 px data rows, 28–32 px panel headers, an 88–104 px expanded ribbon and a 24 px status bar. Allow 8–12 px panel padding, 16–20 px dialog padding and 3–5 px corner radii. These are logical pixels. Check text clipping, keyboard reachability and density at supported window sizes and display scales.

Use a compact raised button for actions in library toolbars and inspectors. Familiar actions can use a glyph with a tooltip and accessible name. Keep a visible verb when the target or effect needs clarification.

Give each command a distinctive silhouette using the shared scalable icon system. Target 24–28 px for primary tools and 16–18 px for secondary tools. Use blue for geometry, green for connections, amber for annotations, red for destructive commands and neutral ink for general actions. Colour supplements shape and label. Selected controls pair a fill with its foreground for both glyph and text.

## Editing and management

- Share property sections and field controls across drawing objects, cable types and manufacturer parts. Put frequent edits first. Offer identification, electrical, construction, connections, mechanical, manufacturer and revision sections as applicable.
- Use dedicated, resizable management workspaces for cable, symbol, manufacturer part, connector and drawing template libraries. Keep the category browser, searchable and sortable item list, and selected item inspector visible together. Retain search and filters while editing. Show dirty state, current and historical revisions, revision selection, Save and Revert. Give reversible removal and permanent deletion distinct commands.
- Host manufacturer parts in a detached modeless native window, matching symbols and cables. Remember bounds independently, preserve pending fields on refocus and keep the main drawing available. Explicit project imports reconcile through the shared controller and leave the catalogue open. Native close/quit protect unpublished fields; browser hosts retain the in-app fallback.
- Use the shared catalogue inspector for item details. Its fields scroll independently of the save and revert actions. Use the shared catalogue tag editor for removable pills, keyboard entry and suggestions from the active library. Each library owns its publication commands, revision rules and data.
- In the manufacturer library, use the same catalogue column visibility/order/width/filter/sort controls as cable and symbol lists. Group manufacturer, series, model and manufacturer number, then internal identification, sourcing, connections and fixed representation references. A symbol reference can preselect the separate structural mapper. Save mapped defaults independently in each direction; new symbols automatically use their default manufacturer part, while existing sheet part reassignment preserves the drawing. Keep a global optional connection count and reference notes for every part class, with checked electrical declarations in a separate advanced group.
- In the manufacturer library, offer an optional Series and embedded reference picture per exact revision. Search, sorting and manufacturer-specific series filtering use readable series names. Mark required declaration fields, focus the first missing input on publication and explain how to correct it. Keep series and reference pictures separate from electrical requirements and project drawings.
- Start the manufacturer inspector with the reference-picture slot and compact overlaid Add/Replace/Remove controls. Show a classification-specific connector/device placeholder when empty. Keep the picture visible above collapsible Properties; edits and validation reopen the required groups. Expose **Edit manufacturer part** alongside publication controls; changes publish a new immutable revision and retain existing project selections.
- Offer List/Thumbnail view controls in manufacturer results, matching symbol browsing. Preview cards show exact-revision photos or classification placeholders and readable identity/revision labels. Keep search/scope filters and selection shared across views, retain table preferences and remember the chosen view. Protect unfinished edits and support keyboard card navigation.
- Collapse search results to one entry per library definition in symbol, cable and manufacturer catalogues. Provide an explicit revision selector in the selected item's inspector. Prefer the selected matching revision, otherwise the recommended/current revision or newest available revision; search may find historical bodies without multiplying results. Keep source collections distinct and duplicate definitions independent. Revision browsing never adopts an update into a project, and pending edits lock the selector. Symbol category trees likewise show one item per definition instead of expanding every revision into search results.
- Use a manufacturer category → manufacturer → series → model → part tree instead of separate category/series dropdowns. Selecting any node filters its descendants in both result views. Keep Project declarations and Removed parts available, show definition counts and protect unfinished edits. Other catalogue trees retain the same descendant-scoping behaviour.
- Combine column-header filters with AND across manufacturer, symbol and cable lists, alongside global search and tree scope. Keep active predicates visible with a small × for clearing each independently; header crosses and removable filter chips share the same state. Carry predicates and removable chips into thumbnail views, retain unrelated filters through sorting/reordering, and keep Escape/IME input local to the filter being edited. Filtering is workspace presentation, not a document/library edit.
- In the cable library, show cable type and core count in the list. Keep classification and description near the top of the inspector and put construction, ratings, mechanical data, signal performance and revision history into sections. Category names and sample parts in design sketches represent examples.
- Size dialogs to the task. Group related fields, align labels, use predictable action positions and preserve keyboard navigation. For junction creation, show type, designation, terminal, subsystem and selected-end summary. **Create & place** should return directly to graphical placement.
- Use contextual menus, double-click editing, shortcuts, command search, cross-probing and direct manipulation where they shorten a workflow. Show immediate feedback. Prefer direct undoable edits for routine actions. Consider the properties panel for operations that need configuration while the drawing stays interactive.

## Object labels and validation messages

Use the names and references engineers can find on the drawing, in the project tree or in the library. Apply this to visible labels, option text, tooltips, accessible names and descriptions, status messages, canvas hints, and human-facing report previews.

| Object | Preferred label | Context for distinguishing matches |
| --- | --- | --- |
| Device or terminal | Device designation and terminal number, such as `-Sensor:1` | Subsystem or assembly path and, for a placement, sheet number |
| Wire, cable core or drawn path | Wire number, cable designation and core mark, or an endpoint pair such as `-Sensor:1 ↔ Free end` | Sheet or view name, endpoint A/B, and section number when editing a segment |
| Cable, screen, pair or bond | Cable designation and authored reference, or a local label such as `Screen 2` | Cable name, covered cores, or connected terminal |
| Document, sheet or drawing view | Document or sheet number and title, or the view name | Parent document, subsystem, sheet role or placed view |
| Library item, template, revision or variant | Item name, manufacturer and order code where relevant, published revision label and variant name or size | Category, catalogue source, current or historical state |

- Put internal IDs, revision keys and tokens in typed request values and state. Project a separate display label at the desktop bridge when the model owns the name or scope. Reuse existing captions for electrical references and resolve names from the captured revision used by the operation. For before-and-after reviews, resolve each name on its own side so removed items still have readable labels.
- Use an object type and available context when a name is missing, such as **Unnumbered wire** or **Terminal no longer available**. Where names collide, show a meaningful scope, endpoints, role or location. If those still match, use a local ordinal within the displayed group and give the user a way to verify the intended item, such as highlighting its drawing placement. Keep selection and commits tied to the captured typed identity.
- Format validation at the presentation boundary using typed errors and the affected objects' display labels. State the problem, and give the next action when there is one. For example, **Can’t join to the middle of this cable. Choose a free end, device pin or junction.** For unexpected failures, show a plain operation-level message and retain detailed diagnostics for support. Apply the same policy to disabled command reasons and errors rendered by the frontend transport.
- Show backend identifiers only in explicitly diagnostic or support workflows where they serve a concrete purpose. Put copyable technical details behind a clearly labelled action or a collapsed **Technical details** section. Engineering identifiers such as wire numbers, part numbers and published revision labels remain ordinary user-facing data.
- When reviewing a changed surface, check render paths for visible text, tooltip and accessible attributes, option labels and errors. Test with duplicate designations, unnamed objects and a rejected operation where the surface supports them. Assert the expected readable labels and that the action still affects the exact selected item.

The [desktop identifier audit](ui-integration-plan.md#desktop-identifier-audit) records the remaining places where this policy needs to be applied.

## Implementation and acceptance

Extend the shared tabs, command groups, toolbar and icon buttons, trees, tables, inspectors, sections, inputs, dropdowns, dialogs, context menus, document tabs, status and validation controls. Register actions through the existing dispatcher. Preserve electrical semantics, history, text input, focus return and revision checks.

Define default, hover, keyboard focus, pressed, selected, disabled, invalid and unsaved states. Use a visible focus indicator and readable foreground/background pairs. Keep transitions functional and respect reduced motion. Measure large tree and list workflows and virtualise when needed. Support high-DPI displays and user-adjustable interface scale.

Keep panel widths and collapse state, ribbon state, open tabs, library window dimensions, table column widths, theme and scale in workspace preferences. Provide a reset to defaults. Scope document-specific restoration to the correct project.

| Order | Delivery slice | Review before moving on |
| --- | --- | --- |
| 1 | Shared design system | Validate semantic tokens, type, density, controls and states across palettes. Check selected and disabled glyphs as well as text. |
| 2 | Application shell | Check panel boundaries, canvas visibility, document tabs and contrast with both panes open, resized and collapsed. |
| 3 | Ribbon and icons | Review common commands at actual icon sizes, group organisation, tooltips, keyboard access and tab-only collapse. |
| 4 | Reusable inspector | Exercise single, mixed and read-only properties with real drawing and catalogue objects. |
| 5 | Library management | Exercise search, sort, revision browsing, save and revert on a representative large catalogue without losing list context. |
| 6 | Dialogs and interaction | Walk through junction creation and placement, including cancellation, keyboard use and error recovery. |
| 7 | Workspace customisation | Check persistence, docking, scaling, alternative themes and reset across sessions. |

Accept each slice against real workflows. Equivalent controls should behave consistently across modules, commands should remain recognisable at a glance and dense views should retain usable drawing space. Include contrast checks, keyboard and pointer checks, small-window and display-scale review, and the repository's electrical regression gates.

## Text properties

Group drawing text under Content, Appearance, Geometry and collapsed Advanced properties. Use the shared font toolbar across editable text surfaces. Offer the styles and alignments supported by each owner. Keep exact colour entry inside the swatch picker. Show inherited formatting and mixed selections, and offer per-property resets where inheritance is supported.

Use independent anchor coordinates in the active drawing units. Stepping and direct entry use the same pending transaction. Preserve the other axis for every selected object. Multiline content accepts line breaks with Enter, commits with Ctrl/Cmd+Enter or field completion, and cancels pending edits with Escape.


The symbol/manufacturer mapper is a separate modeless native window, with a browser dialog fallback. The schematic uses the same reference-mapping control in a captured project review. Show only the target symbol, MFP choice with **Browse MFP library…**, Automatic/Custom mode, short match count and Apply/Cancel. Browse uses the MFP library’s shared manufacturer/series/model tree, searchable columns and list/thumbnail views in a selection-only dialog. Confirm returns an exact revision; Cancel changes nothing. Schematic browsing uses the review’s captured catalogue metadata rather than re-querying sources. A symbol-library or schematic target is fixed and readable. New pairs automatically match unique identical references; preserve saved Custom links and keep the custom draft while switching modes. Custom reveals compact labelled endpoint lists for click, keyboard or drag links, with individual × removal. Every symbol pin maps distinctly; unused MFP connections are acceptable. Omit mandatory previews, empty photo panels, requirements/source editors, compatibility/BOM lists, acknowledgement and library-default checkboxes. Assigned MFPs sit beneath symbols; default-part management belongs in the symbol inspector. Guard dirty source switching, close/quit, IME and interrupted-window recovery. Missing electrical data remains Unverified in diagnostics while known incompatibilities reject coherently. New placements retain the chosen default and existing occurrences stay pinned. See [ADR 0166](decisions/0166-reference-only-part-assignment.md).
