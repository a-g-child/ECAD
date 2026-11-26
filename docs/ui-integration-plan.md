# UI integration and workflow plan

Status: agreed direction, 2026-11-20. UI1 has Drawing Arrange plus Electrical/Review group dropdowns and saved pins; UI2 has its first existing-command rollout. Remembered Drafting/Inspecting layouts and working-only Library access are implemented; broader consolidation and later integration slices remain pending. Consolidate the working desktop before expanding the next major feature area. Use the supplied SolidCraft screenshots as a reference for clear command groups, distinct icons and optional ribbon pins. Keep ECAD’s existing shared shell, real editor sessions and command architecture.

The first delivery should make existing functionality easier to find and leave more useful drawing space. Later deliveries should connect working headless capabilities to complete user flows. Features whose engine or application policy is still missing need separate implementation, rather than an enabled-looking button.

The [roadmap](roadmap.md) owns priority relative to other work. This plan defines the UI work within that queue; the [capability checklist](implementation-checklist.md) remains the implementation inventory.

## First implemented slice

Drawing → Arrange now supplies a complete command dropdown with independent pin/unpin, ordering and reset controls. Move/Rotate/Mirror are the defaults; up to four pins occupy the existing reserved width, and additional pins remain in the dropdown. View → Customize drawing ribbon… and command search open the same controls. Versioned workspace preferences preserve unknown references and report invalid/unavailable storage. Shared icons are checked and Delete/Close have distinct artwork. The pending-field menu-heading regression is covered by real browser checks. This is the first group, not a complete ribbon redesign. See [ADR 0115](decisions/0115-drawing-arrange-ribbon-pins.md) and the [verification record](implementation-checklist.md#drawing-arrange-ribbon-pins).

The next delivered slice adds Electrical → Devices/Wiring/Connections/Cables/Hierarchy/Parts and Review → Inspect/Export CSV/Revision updates. All nine groups reuse the saved pin/dropdown controls and existing registered workflows. Labels, numbering and the six existing CSV formats are available in complete dropdowns. Distinct engineering icons and sheet-ribbon restoration across definition-editor visits are implemented. See [ADR 0116](decisions/0116-electrical-and-review-ribbons.md) and the [verification record](implementation-checklist.md#electrical-and-review-ribbon-groups).

The next UI2 delivery adds remembered Drafting/Inspecting layouts, shared pane persistence and explicit preference recovery, with registry actions in View/search. Library now shows only its working symbol/template tools and directs project part mapping to Electrical → Parts. See [ADR 0117](decisions/0117-remembered-workspace-layouts.md) and the [verification record](implementation-checklist.md#remembered-workspace-layouts-and-library-access).

Command discovery now searches registry descriptions/keywords/categories and actual command locations, with ranked multiword results, visible help/unavailability and protected local keyboard browsing. See [ADR 0118](decisions/0118-command-discovery.md) and the [verification record](implementation-checklist.md#registry-backed-command-discovery).

File consolidation is delivered: project lifecycle/metadata/profiles use File and Quick access, and labelled command search is visible in the application header. The duplicate File ribbon and permanent scroll banner are removed. See [ADR 0119](decisions/0119-file-menu-and-search-access.md) and the [verification record](implementation-checklist.md#file-menu-and-visible-search).

The next visual refinement separates ECAD-owned palette families from Light/Dark/System,
adds semantic editor identity colours and moves the retained editor tabs to bottom
pills. See [theme analysis](interface-themes.md) and
[ADR 0129](decisions/0129-interface-palettes-and-bottom-editor-pills.md). Existing
SolidCraft theme/UI material is not imported; its current interface licence needs
maintainer permission for reuse in another product.

## Initial interface findings

At the initial audit the desktop had 125 registered actions, shared sheet/template/symbol editors, a compact ribbon, secondary command dialogs, an Edit menu and command search. Existing action availability, effective shortcuts and captured contexts should remain authoritative.

Inspection of the running browser UI at 1360 × 880 and 960 × 640, together with the command definitions, identified these pre-prototype issues:

| Finding | Effect | Proposed change |
| --- | --- | --- |
| Recent electrical workflows are concentrated in a long Edit menu | Parts, numbering, junctions, bridges, hierarchy and subsystem adoption are easy to overlook | Give them named electrical/review groups with complete dropdowns |
| The ribbon has grouped commands and More menus, but no pinning | Users cannot promote their frequent secondary operations | Add independent Pin/Unpin controls and saved defaults per editor context |
| Shared SVG controls have 22 icon keys; `close` and `delete` ribbon keys currently fall back to Properties | Different actions can have the same misleading image | Complete a semantic icon inventory and validate every icon reference |
| Many shapes, management operations and library commands share generic icons | Shape, symbol, physical part and catalogue operations are harder to distinguish | Use distinct silhouettes with consistent size, weight and accent rules |
| Commands use small captions, while some groups leave considerable unused width | The UI is compact without always being easy to scan | Improve icon/label hierarchy and reduce generic More navigation |
| Both side panes open at minimum width | A 960 px workspace leaves approximately 420 px for the canvas | Offer a remembered drafting layout with the inspector collapsed; retain an explicit inspecting layout |
| The blank inspector occupies its full 304 px width | An unselected drawing loses space to instructional text | Put initial help in an empty-state/help affordance; make pane visibility a deliberate layout choice |
| Library contains prominent planned Parts/Shared blocks/Revisions controls | Project part mapping and bundled revision adoption can appear unavailable | Distinguish working project operations from unfinished catalogue operations; remove planned placeholders from everyday command groups |
| Electrical explorer right-click currently selects/focuses an object | Users still need to find the relevant operation elsewhere | Add context actions backed by the same action IDs and captured targets |
| Most new engineering operations use complete modal forms | Repeated target choice and loss of drawing context interrupt work | Preselect context and distinguish ordinary tool input, reports and structural reviews |

Static ribbon/menu references do not establish whether an action is missing. Symbol-library buttons, template controls, grid controls and tab operations have their own working surfaces. Likewise, an action disabled in the sheet editor may work in the symbol or template editor. Audit complete flows in their owning context before calling them unexposed.

## Proposed workspace

Keep one central bottom pill strip for open sheets, templates and symbols. Show editor type, full names in tooltips and unsaved state. Do not introduce project tabs that imply working multi-project sessions before desktop `ProjectWorkspace` integration exists.

```text
Quick access   File  Edit  View  Help       Active project        Search commands
Drawing | Electrical | Library | Review | active Template or Symbol tools
Named command groups: preferred buttons above, complete group dropdown below
Project explorer       Drawing or definition canvas       Properties or collapsed rail
                       Active tool input when needed
                       Open editor pills
Selection / tool prompt                         Units  Zoom  Fit  Grid
```

This is an information layout, not a commitment to new pixel dimensions. Start with the current 96 px ribbon envelope. Prototype roughly 24 px icons and 12 px captions within it, then check fit and readability before changing shared height tokens. A larger screen is not a reason to fill every available slot with commands.

Use a common shared Selection/Draw/Arrange/View structure across drawing, template and symbol contexts, with electrical, table or pin groups supplied by the real editor. Keep shared commands in predictable positions. Remember the user’s relevant ribbon choice across editor switching rather than resetting it during unrelated selection updates.

### Ribbon groups and default access

| Surface | Groups | Initial prominent commands | Extended dropdown commands |
| --- | --- | --- | --- |
| Quick access and File menu | Project/history | New/Open, Save, Undo, Redo | Project information, profiles and supported lifecycle operations; distinct project save versus library publication |
| Drawing | Select, Insert, Draw, Arrange, View | Select/Properties, Text/Picture, Line/Path, Move/Rotate, Fit | Rectangle, Mirror, Align/Distribute, grid and sheet/default settings |
| Electrical | Devices, Wiring, Cables, Connections, Hierarchy, Parts | Symbol/Existing, Wire/Endpoints, Cables, Junction/Bridge, Hierarchy, Device/Cable part mapping | Route editing, numbering, spare cores and construction through their existing cable flow, connection labels, navigation and supported context operations |
| Library | Symbols, Templates, Subsystems | Working symbol/template browsers | Existing revision/copy/import/publish operations in their correct scope; subsystem catalogue operations appear when their UI is implemented |
| Review | Diagnostics, Reports, Updates | Diagnostics, Connections, revision review | Existing CSV formats; symbol/template/subsystem adoption; BOM and continuity once integrated |
| Active Template or Symbol editor | Definition, Draw, Table or Pins, Arrange | Commands appropriate to the active definition | Infrequent draft management, validation and explicit project/library publication |

File remains available in the menu; its duplicate ribbon tab is now removed after relocating its useful controls. Keep menu and palette access during migration. The first Electrical defaults must be a small usable set, not every operation listed in this table. No new underlying capability is implied by a proposed group.

### Group dropdowns and ribbon pins

Each group footer opens a compact command list with icon, readable name and current shortcut. Descriptions and disabled reasons use hover tooltips and accessible descriptions; full names remain available when labels ellipsize. Pin/reorder guidance uses tooltips, while saved-preference problems remain visible. A row has separate **Run command** and **Pin to ribbon** controls. Pinning changes presentation and must not run the command, complete property fields, change selection or enter project undo.

Pins belong to an editor context and command group, keyed by stable action ID. Supply useful defaults, explicit Unpin, ordered customization and Reset group/Reset ribbon. An entirely unpinned group still has its dropdown. Persist preferences through the existing workspace preference mechanism, outside project data and electrical libraries. Version the preference payload, validate it before installation, and retain/report unknown saved references rather than silently losing user choices.

The pin control must work on keyboard focus and touch, not only hover. Keep the dropdown open while pinning, preserve focus, and distinguish pin clicks from row activation. Opening a group captures the current editor, selection and revision before menu focus changes; executing a command uses the existing dispatcher. A stale target cannot be replaced with the latest selection.

On narrow windows, move lower-priority visible pins into the group dropdown without deleting their saved pin state. Avoid document-level horizontal scrolling or changing ribbon height when selection changes. Provide readable tooltips containing the name, purpose, actual shortcut and reason an operation is unavailable.

### Icons and visual hierarchy

Extend the existing SVG system. Use one visual language with consistent view boxes, stroke weights, optical size and limited accent colour. Keep short text labels on ribbon commands; colour alone must not distinguish an operation or status.

Prioritize unmistakable differences between electrical Wire and graphical Path; a single conductor and a cable bundle; a junction, terminal bridge and internal link; a schematic symbol and physical manufacturer part; device-part and cable-part mapping; template and symbol libraries; and revision review versus publication. New/Open, Save/Publish, Delete/Close and Fit/Zoom also need distinct images. Define Delete and Close explicitly and replace the silent generic fallback with a checked icon reference contract.

Keep planned features out of normal command groups. A capability/help view may explain future scope. A working command unavailable for the current selection stays in its expected position with a reason; it should not be labelled planned.

### Canvas space and panels

Offer remembered **Drafting** and **Inspecting** layouts. Drafting opens the explorer with the Properties rail collapsed; Inspecting keeps both panes open. At the current 236 px explorer and 28 px collapsed rail widths, the minimum-width canvas can have roughly 696 px before borders, compared with about 420 px with both panes open. These are layout arithmetic targets, not measured editing-performance gains.

Pane resizing/collapse is an explicit user action or a window-size layout decision. Ordinary selection and validation messages must not move pane boundaries, reset the camera or unexpectedly change zoom. Keep Fit explicit. Preserve field-completion and invalid-draft protection when closing a pane or changing editor.

Use the page tree as the primary sheet opener. Evaluate moving the second Open sheet selector into a compact header/chooser while preserving a clear route to reopen closed sheets. The permanent scroll-instruction banner is now replaced by visible command search; retain focused help and active-tool guidance. Keep connection and diagnostics tables inside their existing bounded report area.

## Visual direction: compact workbench

Status: visual direction added from the supplied SolidCraft references, 2026-11-20. The first production foundation is implemented: shared theme/density tokens, Appearance preferences and compact segmented grid settings ([ADR 0120](decisions/0120-appearance-foundations-and-segmented-choices.md)). The first workbench rollout adds distinct drawing glyphs, larger ribbon icons and aligned electrical/page-tree rows. Definition/catalogue trees now share semantic rows and selection styling ([ADR 0122](decisions/0122-definition-and-catalogue-tree-presentation.md)); shared header/menu styling and bounded keyboard-accessible menus are also implemented ([ADR 0123](decisions/0123-shared-headers-and-bounded-menus.md)); Preferences now has real Appearance, Layout and Measurement units pages with search and page reset ([ADR 0124](decisions/0124-navigable-workspace-preferences.md)). Shortcut/input settings and floating tool hosting remain pending. It extends the earlier functional consolidation with compact dialogs, clearer trees/ribbons and navigable preferences. The earlier light-only constraint applied to the first functional prototype; light, dark and System-following appearance are now part of this exploration. System/Compact is the initial workspace choice; saved preferences take precedence.

Use the reference's disciplined spacing, aligned controls, clear selection states and restrained surfaces. Keep ECAD's electrical vocabulary and workflows. A dark shell alone does not supply the intended improvement. Compare layouts at the same logical viewport size: high-resolution screenshots cannot establish how many usable controls fit in ECAD.

The ribbon, browser and inspector now use inset floating-style cards over a shared canvas surround, with rounded corners, themed shadows and consistent 8 px gaps ([ADR 0128](decisions/0128-floating-workbench-surfaces.md)). They remain anchored to the shared shell tracks; free dragging and floating tool hosting retain their separate follow-up contracts. The ribbon body remains 96 px high and collapse controls continue to reclaim their existing tracks.

### Shared visual language

- Use named surface tokens for application chrome, panels, raised menus/dialogs, input fields, canvas surroundings and drawing paper. Define light/dark values centrally rather than accumulating per-dialog colour overrides. Keep a restrained selection accent, visible focus rings and distinct hover/selected/disabled/error states.
- Retain readable body labels around 12–13 CSS px, with supporting text around 11–12 px. Gain density through alignment and reduced repeated padding, rather than shrinking every label. Short section headings and subtle separators replace repeated boxes and large instructional paragraphs.
- The first production tokens use 28 px tree rows and 32 px shared dialog controls in Compact, with 32 px rows and 36 px controls in Comfortable. Page disclosures now use the same row heights as their sheet children. Use a common 4/8/12/16 spacing scale and moderate 5–8 px corner radii. Preserve larger effective touch targets, keyboard focus and long/localized names.
- Give primary ribbon commands clearer 22–24 px semantic icons with short labels. Keep complete dropdowns and independent pins. Prototype readable vertical icon/label buttons within a bounded ribbon envelope, then measure against the current 96 px shell before adopting a new height. Do not turn spare screen width into more default commands.
- Align tree disclosure, object icon, label and status columns. Use distinct sheet/device/cable/subsystem icons in place of letter badges where the model supplies a real type. Reduce indentation and section padding; keep names, selection and ownership states readable. Extra status actions must not unexpectedly change row width on hover.
- Keep explicit drawing colours, source appearance and exported paper independent of interface theme. Dark chrome may surround a light sheet; changing theme must not recolour authoritative geometry or rewrite project styles.

Project properties, company/contact profiles, drawing defaults and sheets/paper now share the compact frame as well. Native forms retain their controls and submit semantics; long fields scroll while validation and action footers remain visible. Profile library and sheet management actions sit beside their selectors. See [ADR 0126](decisions/0126-shared-form-dialog-presentation.md).

### Choose controls by the decision

The second preferences reference is also an interaction model: important small choice sets are visible together. Do not convert every field to a dropdown or every enum to a row of buttons.

| Decision | Preferred control | ECAD examples |
| --- | --- | --- |
| Two to five short, mutually exclusive choices that fit clearly | Labelled segmented radio group | System/Light/Dark, Compact/Comfortable, grid Dots/Lines, display units |
| A few alternatives whose spatial effect matters | Small labelled visual choices | Drafting/Inspecting pane layouts, paper orientation, text alignment |
| One independent yes/no setting | Checkbox or switch with an explicit label | Show grid, preview geometry; use one consistent application policy |
| Several independent choices | Checkboxes or independently selected chips | Import selected profile fields; never imply mutual exclusion |
| Many, dynamic or long choices | Searchable combobox/list, or a bounded chooser | Real devices, cables, exact revisions, manufacturer sources, fonts |
| Exact numeric values | Aligned numeric input and explicit unit | Position, spacing, size and physical ratings; preserve exact values through unit display changes |
| An operation rather than a value | Normal action button/menu | Save, adopt, publish, make local; these are not setting toggles |

Segmented choices retain labels and a clear selected state in both themes. Production components should use native radio inputs/labels with a fieldset/legend and normal keyboard ownership. Wrap or change to a stacked radio presentation when labels no longer fit; do not clip them or silently change their meaning. Icons support the text. A compact source badge must still distinguish inherited, explicitly overridden and read-only source-owned values.

### Dialogs and tool panels

Small tool views use a compact title/icon/close header, aligned label–control rows, bounded advanced sections and a predictable action footer. Put units inside the value row and show the captured selection in a readable selection field. Avoid permanent blank error areas; show validation where it belongs while retaining exact invalid input. Preserve the existing shared control and completion policies.

The concept compares two real layout alternatives: a small floating tool near the canvas, and a tool docked alongside the drawing. Floating tools keep more canvas width but can cover content; docked tools provide predictable placement but consume a track. Keep the existing docked workflow as the initial implementation baseline. A floating host is a separate follow-up: it needs explicit focus, Escape, selection-picking, bounds, placement persistence and narrow-window contracts. Styling alone must not silently rehost a command or change its captured proposal.

Ten captured engineering review dialogs now use a shared compact header, scrollable body, visible validation and fixed footer ([ADR 0125](decisions/0125-native-menu-reliability-and-review-dialogs.md)). Project forms also use the shared frame ([ADR 0126](decisions/0126-shared-form-dialog-presentation.md)). Symbol placement, separate-symbol saves and symbol/template revision reviews now use it too ([ADR 0127](decisions/0127-symbol-and-template-review-presentation.md)); remaining specialised catalogue and creation surfaces are separate migrations. Reports, source comparisons and structural adoption/mapping reviews keep enough space for complete evidence and explicit Apply, with automatic comparison in the ADR 0154 forms. Their information must not be hidden solely to imitate a small fillet dialog. Shared styling can modernize these surfaces without changing review authority or publication/history boundaries.

### Preferences as a navigable workspace

Use a compact preferences window with a stable category rail, preference search, a consistent content column and a predictable footer. Group settings by user intent; expose only implemented pages. Appearance, Layout and Measurement units are implemented. Broader Input settings remain a later page. Shortcut editing remains its own missing integration; do not present a nonworking remapping page as finished. Avoid importing irrelevant 3D/assistant/plugin categories from the reference.

Keep scope visible: application/workspace preferences belong outside project data, while project drawing defaults, sheet overrides and immutable library sources retain their own editors and ownership rules. Display units do not change exact document values. New-object defaults must not appear to restyle existing objects. Preference search should find real labelled fields and aliases, then reveal the owning section.

The implemented edit contract keeps appearance/layout previews transient and units staged until Apply; Cancel restores the latest applied baselines, including newer external commits; Apply persists a validated candidate and advances the preference baseline; OK applies and closes. Page reset edits the candidate until applied. Existing immediate pane/pin controls retain their current behavior. Reuse their versioned stores and explicit corrupt/future-data recovery rather than overwriting unknown settings during a visual migration.

### Bounded delivery

1. **Visual exploration — available now:** compare floating/docked tool concepts, tree/ribbon hierarchy and preferences with visible choice rows. Theme, density, category search, units and grid choices are local prototype interactions. They do not change a project or install an application theme.
2. **Shared foundations — first production slice delivered:** semantic surface/spacing/type/control tokens, light/dark/System palettes and Compact/Comfortable density are working through Appearance preferences. The compact grid dialog uses shared native radio choices. Restyle one existing dialog and a shared inspector section with their existing bindings. Check contrast, invalid fields, native selects, focus, IME and exact units.
3. **Workbench rollout — first slice delivered:** Drawing/Template/Symbol primitive commands use distinct line/path/rectangle/ellipse/picture glyphs; ribbon commands use 20 px icons and 11 px captions within the existing 96 px envelope. Electrical/page trees use semantic SVGs, aligned 16 px hierarchy steps and shared 28/32 px row heights. The follow-up adds shared definition rows, selection projections, local-pin/table/cell glyphs and bounded catalogue labels ([ADR 0122](decisions/0122-definition-and-catalogue-tree-presentation.md)). Shared header/menu styling now retains the fixed shell tracks, with readable titles, semantic command glyphs, live shortcut columns and viewport-bounded menus ([ADR 0123](decisions/0123-shared-headers-and-bounded-menus.md)). Validate saved pins/layouts, long names and selection stability at 960 × 640, 1360 × 880 and larger viewports. Record usable tree rows and canvas bounds before claiming a space improvement.
4. **Preferences integration — first slice delivered:** the existing registered entry now opens Appearance, Layout and Measurement units categories with alias/field search, native choice rows, preview/cancel/apply and per-page reset. Invalid unfinished lengths reject unit Apply before other baselines advance. Unsupported data is retained until explicit reset/apply; failed writes report session-only behavior. Broader Input/shortcut pages and visual layout cards remain pending ([ADR 0124](decisions/0124-navigable-workspace-preferences.md)). Keep incomplete settings out of the normal navigation. Verify preview/cancel/apply/reset/reload and unavailable storage.
5. **Optional floating tools:** adapt one existing short tool only after the shared style is coherent. Keep the current dispatcher, original targets/revisions, closed previews and exact undo; verify that opening a tool or changing selection does not unexpectedly resize the workspace.

Use the existing [testing strategy](testing-strategy.md) for production changes. The concept is a visual/local-interaction check, not proof of native webview input, actual persisted preference behavior, engineering edits or accessibility across platforms.

## Capability integration inventory

### Working UI that needs clearer access or a more complete flow

| Capability | Current access and limit | Integration work |
| --- | --- | --- |
| Manufacturer and cable part mapping | Working captured reviews in Edit/search, with current BOM observations | Electrical → Parts, device/cable context actions, selected occurrence preselection, clear source-owned status |
| Connection labels and connector profiles | Working authoring/import review and live drawing | Electrical → Labels, selected-device entry and clear distinction from ordinary annotation |
| Wire endpoints, numbering, junctions and bridges | Working tools/reviews, largely in Edit/search | Electrical groups and terminal/conductor context actions; reuse existing captured review and drawing approval semantics |
| Cable cores, spares, pairs, screens and bonds | Working cable review with distinct grouping/construction state | Clear cable entry, named subsections and selected-cable context; expose the existing operations without inventing separate authorities |
| Hierarchy overview/detail | Working numeric layout, explicit navigation and local subsystem/interface authoring | Hierarchy group, obvious drill-down/back and selected-subsystem context; pointer placement is additional work |
| Subsystem adoption | Working review of already bundled revisions only | Review → Updates and pinned-subsystem context; do not present this as a complete shared-library browser |
| Symbol/template revision and library flows | Working scoped browsers, editors and adoption | Consistent Open/Edit/Place/Copy/Publish/Adopt language and distinct icons; preserve immutable revision and draft boundaries |
| Diagnostics, connection table and existing CSVs | Reports menu and some secondary ribbon access | Review/report entry; group existing wire, numbered, physical, device-inventory, terminal-bridge and cable-structure exports by purpose |
| Physical fields and manual wire numbers | Typed properties and batch workflows already work | Inspector/context discoverability, exact units and ownership explanations; do not duplicate area ownership in a part dialog |

### Headless foundations and desktop integration

| Capability | Verified foundation | Required UI/application integration |
| --- | --- | --- |
| Make local and forget ancestry — UI3.7 delivered | Undoable instance-state commands, registered captured reviews and pinned/local root context | Explicit occurrence/root and source identity, retained historical ancestry and exact undo; broader local-variant merging remains separate |
| Subsystem catalogue import and placement | Immutable library files, explicit import and `instance_commands` with total identity mappings | Catalogue chooser/browser, exact revision preview, native file/revision guards and captured placement. Keep import, placement and adoption separate |
| Shared subsystem publication, recommendations and known use | Cooperative publisher, immutable bodies and advisory registered-file scans | Scoped library workflow with read-only use/freshness information and clear failure states. Arbitrary occurrence extraction for publication is additional application work |
| Device/cable BOM and detailed mappings — UI4.2 delivered | Real-occurrence report views, exact-revision quantities, mapping/findings and guarded native/browser CSV exports | Device BOM, cable assembly BOM and cable core mapping formats are explicit. Existing device-inventory CSV remains separate; procurement and material lengths remain outside scope |
| Terminal/cable connection exports and internal-link listings | Headless connection/link report encoders | Explicit report/export actions. Existing cable-structure and terminal-bridge CSVs are different outputs and already have UI |
| Device-internal fixed links and continuity | Validated link commands and `ContinuityReport` | Captured membership authoring plus read-only connectivity inspection. Display internal links separately from physical wires and installed bridges |
| Keyboard remapping | Registry, compiler and strict override serialization | Settings editor with conflict feedback, atomic installation, reset and protected IME/text behavior; ribbon pins must not depend on this editor being finished |
| Multiple projects | `ProjectWorkspace` isolation in the core | Full desktop/host integration, per-project actions, choosers and aggregate lifecycle; retain R8 as a substantial integration task |

Make local and BOM now have bounded bridge/action/UI integrations. Fixed-link authoring and subsystem catalogue work still require those complete boundaries, not just ribbon buttons.

### Features that still need broader implementation

Local Git currently has real interoperability tests using the Git executable and document save/reload, not an implemented in-app Git service. Status/diff/commit/branch switching need their application/adapter boundaries, dirty-state policy and desktop flows under R7.

Likewise, standalone manufacturer catalogue copying/import/publication and intentional part-revision replacement, arbitrary local assembly extraction/publication, local-variant merge, broader terminal topology editing, multi-occurrence desktop adoption, PDF/print/frozen issues, procurement and mechanical exchange are not hidden finished tools. Template row/column action registration also does not establish a complete insertion workflow. Keep these on their owning feature contracts rather than promising immediate UI exposure.

Hierarchy and connection-label pointer editing, generic selection/bulk-inspector integration and larger table-authoring workflows extend partial desktop flows. Reuse the existing coordinate/tool/control adapters and add the missing application policy where required.

## User flows to improve

1. **Design and wire:** New project → sheet → place symbol/device → connect real terminals → assign cable/core intent → inspect diagnostics → save/export. Keep Wire and graphical drawing commands visually distinct.
2. **Assign a part:** Select a real device/cable → Parts → review requirements/source/map with automatic comparison → Apply → current BOM. If pinned, show the source and a reachable Make local operation outside the review; never silently detach it.
3. **Reuse a subsystem:** Browse exact library revision → import → place independent occurrence → inspect pinned contents → compare/adopt an explicit update. Import/placement are missing UI work; bundled adoption already works.
4. **Revise electrical connections:** Select real terminals/conductors → appropriate endpoint/junction/bridge/internal-link operation → preview electrical and drawing effects → one exact commit/undo. Geometry coincidence never establishes a connection.
5. **Edit a definition:** Open symbol/template → edit draft with shared controls → validate → save to project or publish explicitly → review adoption separately. Switching ribbon tabs does not publish or place anything.
6. **Review and deliver:** Open the relevant report → inspect actual occurrences and unknowns → navigate to the real target → export the captured current revision. Historical output must be explicitly labelled.

Routine fields belong in the shared inspector. Numeric/pointer tool parameters belong in a bounded shared tool area where drawing context matters. Reports belong in a read-only report surface. Structural mapping, adoption and publication keep explicit review/apply semantics. This is a common interaction policy, not a requirement to convert every existing dialog at once.

## Delivery slices

| Slice | Concrete deliverable | Completion evidence |
| --- | --- | --- |
| UI1 Command presentation · Drawing/engineering groups delivered | Semantic SVG inventory, checked icon references, group dropdown/pin component, versioned saved pins and reset, richer accessible command help | Drawing Arrange and nine Electrical/Review groups support run/pin/unpin/reset/restart; wider editor/icon rollout remains; pinning never edits the document or runs a command |
| UI2 Workspace and existing commands · groups/layouts/Library delivered | Electrical/Review grouping, remembered pane presets, readable labels and working-only Library access are implemented; File consolidation and visible command search are also delivered; wider workspace work remains | Sheet/template/symbol layouts work at 960 × 640, 1360 × 880 and a large desktop viewport; all current supported actions have a documented home; narrow overflow preserves pins and canvas bounds |
| UI3 Context and ownership flows | Selection-aware entry points, electrical explorer context menu, Make local/forget ancestry bridge and actions, first shared tool-panel migration | Selected device/cable/subsystem opens the correct captured target; source-owned errors lead to a real explicit operation; cancellation, original revisions, drafts and exact undo remain intact |
| UI4 Missing engineering UI | Separate bounded deliveries for BOM/current exports, fixed links/continuity, then subsystem catalogue import/placement and advisory known use | Each capability completes its user flow against real Rust state, including failures, offline reopening and pinned ownership; catalogue/part mapping/adoption remain distinct |
| UI5 Preferences and flow completion | Keyboard settings, remembered layout details, starter/new/open flow and lifecycle polish coordinated with R7 | Restart/reset and corrupt/unknown preference cases preserve safe defaults and user intent; close/open/editor switching protect all unfinished work |

The Drawing → Arrange prototype starts UI1. Review that concrete result, then apply the shared result to every real editor. Follow with UI2 using existing actions, before adding more feature-specific dialogs. UI3 and UI4 should ship as individual vertical slices, not one large rewrite. UI5 feeds the lifecycle portion of R7; Git and R8 remain their own substantive milestones.

Use bounded working prototypes to assess visual/control choices before a broad rollout. The first functional prototype retained the light theme; the compact-workbench exploration now includes light/dark/System appearances through shared tokens. Theme choice and layout density remain separate decisions.

## Integrated workflow tasklist — 2026-11-21

This refines UI3–UI5 and the existing roadmap rather than creating a separate
feature queue. Deliver bounded, reviewed slices in the order below. Existing
commands and retained editor owners remain the implementation foundation.

Browser acceptance completed on 2026-11-22 with explicit local-server/Chromium
permission: all 280 frontend/browser checks and the desktop gate passed. Updated
pointer fixtures pan through real input around floating panels; chooser/tooltip
expectations and picker fixture cleanup match the delivered UI. Physical native
interaction remains separate. See the
[verification record](implementation-checklist.md#browser-acceptance-after-floating-tool-migration-2026-11-22).

- [x] **UI3.1 Context actions — bounded implementation delivered.** Explorer and
  canvas menus retain exact targets, and selected-member menus preserve groups.
  Canvas groups expose Properties/layout/drawing deletion; explorer groups expose
  Properties. Unsupported commands explain why, and single-object reviews do not
  target an arbitrary member. Capture, cancellation, pending/IME protection and
  stale-delivery guards have automated and browser coverage; physical native
  interaction acceptance remains recorded below. Make local/forget ancestry remain UI3.7.
- [x] **UI3.2 Linked selection and ambiguous picking — bounded implementation
  delivered.** Exact explorer/drawing navigation, physical destination choices,
  current-view cross-highlighting, candidate previews, keyboard starting points
  and additive picking retain stable identities without inferring connectivity.
  Browser acceptance passed; physical native interaction remains recorded below. Sampling is
  representative rather than an exhaustive crossing search.
- [ ] **UI3.3 Active-tool guidance.** UI3.3a–d deliver text/symbol, path/shape,
  movement/layout and wire/route guidance with explicit stages, fixed action
  footers, local validation and exact coordinate disclosure. Bounded repositioning/
  remembered placement policy and physical native acceptance remain before adding
  dragging. Preserve pointer picking, IME, Escape and original preview tokens.
- [x] **UI3.4 Search design objects — bounded implementation delivered.** Commands/
  Design objects modes group actual device/designation, wire number, cable and
  sheet results. Exact explorer reveal and captured sheet opening preserve project
  scope, duplicates, revisions and protected input. Eight recent command choices
  are session-only presentation; persistent recents remain a future preference
  contract. R8 multi-project search is outside this slice.
- [x] **UI4.1 Electrical tracing — bounded implementation delivered.** Read-only conductor/end/representation tracing
  across sheets first; then expose continuity with bridges/internal links shown
  separately from physical wires. Reuse report identities and freshness checks.
  This is new engineering integration, not merely a coloured selection style.
  - [x] **UI4.1a Physical attachments.** `reports.trace` follows actual terminal/
    conductor branches, lists all sheet appearances and protects revision/project
    scope and pending input. Refresh retains the original physical seed.
    [ADR 0142](decisions/0142-physical-connection-tracing.md).
  - [x] **UI4.1b Continuity.** `reports.continuity` separates physical objects from
    bridges, fixed internal links and screen ports/bonds, with real participant
    inspection/location and original-seed/mode refresh. Screen coverage adds no
    conductive edges. [ADR 0143](decisions/0143-declared-continuity-tracing.md).
    Physical native acceptance and large-component measurements remain separate.
- [x] **UI3.5 Repeated sheet placement — bounded implementation delivered.** Explicit
  Place another commits a schematic text/symbol/connection-label preview and
  prepares a fresh one with applicable creation intent. New devices get fresh
  terminals and available designations; existing-device representations and labels
  retain their explicitly chosen equipment. Each placement has independent undo;
  Escape drops only the next preview. Wire stages remain the UI3.3d flow.
  [ADR 0144](decisions/0144-explicit-repeated-sheet-placement.md). Persistent arrays
  and definition-editor creation extensions remain separate.
- [x] **UI3.6 Navigation — bounded implementation delivered.** Compact visited-sheet
  breadcrumbs and Back use existing hierarchy links and registered return actions,
  including reopening closed destination tabs. Named views save/rename/restore/delete
  personal cameras for exact sheets, template variants and symbol definitions.
  File/project ownership and layout compatibility keep views separate from
  electrical data. Shared preference migration remains UI5/R8 work. See
  [ADR 0145](decisions/0145-visited-hierarchy-trails-and-named-camera-views.md).
- [x] **UI3.7 Scope and ownership — bounded implementation delivered.** Inspector
  fields distinguish drawing, electrical and occurrence-parameter scope; source
  rows separate immutable symbol revisions, pinned occurrences and historical local
  ancestry. Definition drafts and drawing/creation defaults explain their effects.
  Registered Make local and Forget ancestry reviews require an exact selected
  occurrence root, retain captured revisions and support cancellation/exact undo.
  Publication and adoption remain separate. See
  [ADR 0146](decisions/0146-explicit-ownership-reviews-and-inspector-scope.md).

- [x] **UI4.2 Bills of materials and current CSV — bounded implementation delivered.**
  Device and cable report views count actual occurrences, group quantities by exact
  manufacturer revision and retain unassigned/unverified content, empty cables and
  spare cores. Mapping/findings and captured inspection use the shared report
  surface. Three registered exports reuse current-value token/revision, native
  destination and browser download guards. See
  [ADR 0147](decisions/0147-actual-occurrence-bom-views-and-current-exports.md).

UI4's remaining connection exports, fixed-link authoring and subsystem catalogue
work remain in the roadmap. UI5's shortcut/input settings
and R7 lifecycle/Git work retain their existing scope and priority dependencies.

### Delivered implementation: UI3.1 captured object menus

- [x] Audit the existing review entry points for exact target preselection.
- [x] Implement object-specific explorer menus through the existing registry and
  dispatcher, with captured target/revision and pointer/keyboard access.
- [x] Verify captured identity/revision, delayed/rejected selection, unfinished
  input and cancellation/command focus handoff with isolated controller checks.
- [x] Execute the real-state review/keyboard/browser acceptance (2026-11-22).
- [ ] Complete physical native pointer/keyboard acceptance. See the
  [verification record](implementation-checklist.md#browser-acceptance-after-floating-tool-migration-2026-11-22).
- [x] Extend the captured menu to sheet-canvas objects with source-specific focus
  recovery and drawing-only operations. The existing symbol menu shares the owner.
- [x] Whole-selection context menus delivered in UI3.2e; broader electrical bulk reviews remain later work.

### Delivered implementation: UI3.2a exact object navigation

- [x] Register Find in explorer / Locate on drawing through the shared action model.
- [x] Reveal exact explorer rows/ancestors without changing the drawing camera.
- [x] Locate exact drawing representations on captured or unique attached sheets,
  preserving normal sheet activation and revision guards.
- [x] Reject guessed physical-object destinations and ambiguous alternative sheets;
  project contextual queries expose actual registry reasons.
- [x] Cover exact/read-only, stale/replay, active-tool, ambiguity and capture/focus
  behavior with focused bridge/controller tests.
- [x] Execute the added browser interaction acceptance (2026-11-22).
- [ ] Complete physical native interaction acceptance.
- [x] Follow with hover cross-highlighting and Select other candidate picking (UI3.2b).
- [x] Physical-object destination choice delivered in UI3.2c. See [ADR 0134](decisions/0134-physical-object-drawing-destinations.md).


## Architecture and acceptance

Keep the core registry/router/dispatcher as the action authority. Ribbon metadata owns presentation and placement, not another implementation of an operation. Palette, menu, context action, shortcut and pinned button must agree on availability, shortcut labels and disabled reasons. Command search now uses descriptions and registry keywords/categories alongside labels/IDs, with ranked multiword matching, real group/menu locations, readable disabled reasons and local keyboard browsing ([ADR 0118](decisions/0118-command-discovery.md)).

Keep presentation preferences outside the authoritative document, project history, immutable sources and publication. Preserve exact ID/revision/unit strings in bridge data, real electrical ownership, source pinning, property override intent and closed proposals. Do not introduce a generic plugin framework or placeholder editors for this work.

For each UI slice, verify real Rust-backed edits, retained selection/camera, stable pane bounds, labels and disabled reasons, keyboard navigation, Escape/focus return, protected IME/control input, native repeats and stale callbacks. Pin tests must cover an independent pin hit target, keyboard pinning, reorder/reset, restart persistence, unknown action references, narrow overflow and untouched document history. Icons must be distinguishable at actual working size in enabled/disabled states, without relying only on colour.

Use `cargo xtask ui` and `cargo xtask desktop` for implementation, plus `cargo xtask full` when Rust/bridge behavior changes. Complete the affected real workflows and record unavailable/incomplete aggregate checks explicitly. Browser testing does not establish physical native interaction or Linux/Windows acceptance. Documentation-only planning does not require an application test run.

## Audit references

- Current command placement: [ribbon definitions](../apps/desktop/src/workspace/ribbon-definitions.ts), [shell menus](../apps/desktop/src/workspace/shell.ts), [command menu](../apps/desktop/src/workspace/command-menu.ts), [command palette](../apps/desktop/src/workspace/command-palette.ts).
- Current presentation and context: [shared SVG controls](../apps/desktop/src/shared/controls/ui.ts), [layout tokens](../apps/desktop/src/styles/base.css), [ribbon styles](../apps/desktop/src/styles/ribbon.css), [electrical tree](../apps/desktop/src/electrical-tree.ts).
- Preserve the [contextual editor contract](contextual-editor-integration.md), [keyboard/action contract](keyboard-actions.md), [compact command decision](decisions/0066-compact-contextual-command-area.md) and [working desktop flows](desktop-prototype.md). Any replacement of the current fixed ribbon arrangement should record its accepted change in an ADR during implementation.
- Headless integration boundaries: [instance commands](../crates/ecad-app/src/command.rs), [subsystem instantiation](../crates/ecad-app/src/instantiation.rs), [continuity report](../crates/ecad-app/src/continuity_report.rs), [device BOM](../crates/ecad-app/src/manufacturer_parts.rs), [cable BOM](../crates/ecad-app/src/cable_parts.rs), [shared library contract](hierarchy-and-revisions.md), [workspace isolation](../crates/ecad-app/src/project_workspace.rs) and [Git interoperability tests](../crates/ecad-adapters/tests/git_workflow.rs).

### Delivered implementation: UI3.2b linked highlighting and Select other

- [x] Real representation/source links projected from Rust ownership; direct,
  current-view hover highlights without selecting, panning or expanding branches.
- [x] Registered Select other in canvas menus, View and command search. Capture
  original SVG hits before the request, preview exact candidates, and choose
  through the existing selection owner; cancel preserves selection.
- [x] Guard pending fields, IME, active tools, foreground panels, delayed replies
  and changed revisions/views/sheets/cameras. Names/kinds remain compact; IDs
  are available in accessible names and tooltips.
- [x] Keyboard-only location fallback delivered in UI3.2d.
- [x] Additive picking and whole-selection menus delivered in UI3.2e. Definition editors retain
  their existing tools. See [ADR 0133](decisions/0133-linked-highlighting-and-object-picking.md).

### Delivered implementation: UI3.2c physical drawing destinations

- [x] Locate on drawing offers actual device/terminal/conductor/cable appearances
  by sheet, view and drawing type, including repeated placements of one view.
- [x] Keep source selection/camera unchanged while browsing or cancelling; preview
  only the current view and navigate only after an explicit choice.
- [x] Validate the chosen source/representation/view/sheet at the original revision
  through the existing registered action and shared input stream. Preserve pending
  fields, tools and retained reviews; reject stale, foreign and replayed choices.
- [x] Keep exact representation navigation fast when the captured or unique sheet
  resolves it; offer a sheet choice for remaining ambiguity.
- [x] Keyboard-only overlap starting points delivered in UI3.2d.
- [x] Additive picking and whole-selection menus delivered in UI3.2e. See [ADR 0134](decisions/0134-physical-object-drawing-destinations.md).


### Delivered implementation: UI3.2d keyboard overlap starting points

- [x] Shift+F10 / Context Menu captures from the selected drawing object without
  requiring a mouse location; View/search prefer that same selected anchor.
- [x] Use bounded, transformed SVG samples verified by actual hit stacks. Preserve
  object identities and stacking order; reject hidden/covered points and empty
  bounding centres. Keep selection, camera, layout and document history unchanged.
- [x] Expire stale pointer locations and selected-anchor proposals. Keep the shared
  action, IME/tool/pending guards, explicit choice and cancellation behavior.
- [x] Execute browser interaction checks (2026-11-22).
- [ ] Complete physical native interaction acceptance.
- [x] Additive picking and whole-selection menus delivered in UI3.2e.
- [ ] Object search and active-tool guidance remain. See [ADR 0135](decisions/0135-keyboard-overlap-starting-points.md).


### Delivered implementation: UI3.2e additive picking and selection menus

- [x] Explicit Add to selection and Shift-click / Shift+Enter preserve the original
  captured group; an already selected candidate stays selected. Replacement and
  Cancel retain their existing behavior.
- [x] Guard the original baseline and expected current context separately, validate
  through a read-only original-revision inspection, and reject delayed/newer
  selection or pending-input conflicts without partial acceptance.
- [x] Preserve selected groups when opening a member's canvas/explorer menu. Canvas
  groups expose whole-group Properties/layout/drawing deletion; explorer groups
  expose Properties. No single-object review silently targets one member.
- [x] Project captured layout availability/reasons for whole-selection commands;
  preserve the host's supported-target restrictions and existing undo commands.
- [x] Execute added browser acceptance (2026-11-22).
- [ ] Complete physical native interaction acceptance. Broader electrical bulk
  reviews, object search and active-tool guidance remain later work. See [ADR 0136](decisions/0136-additive-picking-and-selection-menus.md).


### Delivered implementation: UI3.3a text/symbol placement guidance

- [x] Keep text/symbol content and position stages visible with next-step guidance,
  local preview errors and non-live snap feedback. Retain actual fields/controls.
- [x] Keep the title and real Apply/Cancel footer outside the scrolling field body,
  within the current bounded panel. Exact position is collapsible and initially
  expanded; no panel positioning preference or dragging is introduced.
- [x] Preserve input on preview errors, latest-token draining, composition/newline/
  cancel behavior, exact units and existing-device read-only designations. Avoid
  repeated live stage/error announcements during ordinary pointer previews.
- [x] Path/line/rectangle guidance delivered in UI3.3b.
- [x] Movement/layout guidance delivered in UI3.3c.
- [x] Staged wire/route guidance delivered in UI3.3d;
  define repositioning/remembered placement before dragging. Begin/commit failure
  recovery retains its current lifecycle and needs a separate protocol review.
- [x] Execute added browser interaction acceptance (2026-11-22).
- [ ] Complete physical native interaction acceptance. See [ADR 0137](decisions/0137-text-and-symbol-tool-guidance.md).


### Delivered implementation: UI3.3b path and shape guidance

- [x] Share the retained panel body/footer/error/live-guidance presentation with
  text/symbol placement, preserving actual controls and initially expanded exact
  coordinate disclosure. Hide inactive panels explicitly.
- [x] Show accepted-point path stages and keep Add/Back/Finish/Cancel available in
  the footer. Preserve ordered click intents, pending validation before Finish,
  exact tokens, field values, numeric/canvas Enter distinction and Backspace.
- [x] Add line/rectangle start/finish guidance and Cancel while retaining the
  two-point click/drag completion behavior.
- [x] Guard delayed shape initialization, queued endpoint/start and completed
  replies against session/generation replacement. Protect native summary
  Enter/Space/Tab and coordinate composition/repeated Enter.
- [x] Execute added browser interaction acceptance (2026-11-22).
- [x] Movement/layout guidance delivered in UI3.3c.
- [x] Wire/route guidance delivered in UI3.3d.
- [ ] Panel positioning/dragging policy and physical native interaction acceptance remain. See
  [ADR 0138](decisions/0138-path-and-shape-tool-guidance.md).


### Delivered implementation: UI3.3c movement and layout guidance

- [x] Share retained title/body/footer presentation for Move, Rotate, Mirror,
  Align origins and Distribute origins, with local validation and non-live preview
  feedback. Keep the actual controls and initially expanded exact disclosure.
- [x] Explain reference/destination movement, explicit pivots, alignment coordinates
  and retained distribution extrema. Hide inapplicable coordinates and identify
  unchanged layouts without affecting redo.
- [x] Protect coordinate composition and repeated Enter/Escape. Preserve raw invalid
  input, closed tokens, drag-release draining, generation guards and exact undo.
- [x] Execute browser acceptance (2026-11-22): the complete UI gate passes all
  287 frontend/browser checks; full Rust and desktop gates also pass.
- [x] Wire/route guidance delivered in UI3.3d.
- [ ] Panel repositioning/remembered placement and physical native interaction
  acceptance remain. See
  [ADR 0139](decisions/0139-movement-and-layout-tool-guidance.md).


### Delivered implementation: UI3.3d wire and route guidance

- [x] Share retained body/footer/error presentation for Wire, W conductor-first
  routing and segment/interior-vertex editing. Keep real controls and exact units.
- [x] Explain real source/destination pins, accepted bends, explicit existing/new
  connection choice and existing-route no-edit selection. Preserve automatic
  unambiguous finish, ordered click intent and electrical identities.
- [x] Show the actual segment axis or interior vertex X/Y in native Exact geometry
  disclosure. Protect composition/repeats, part-choice acknowledgement, invalid
  proposal revocation, final drag previews and replaced-tool callbacks.
- [x] Execute browser acceptance (2026-11-22): all 295 frontend/browser checks
  pass, along with full Rust and desktop gates.
- [ ] Panel repositioning/remembered placement policy, dragging and physical native
  interaction acceptance remain. See
  [ADR 0140](decisions/0140-wire-and-route-tool-guidance.md).


### Delivered implementation: UI3.4 current-project design search

- [x] Project snapshot search rows cover physical devices/conductors/cables and
  sheets, preserving exact numbers, duplicates, unplaced objects and document/
  hierarchy context without counting drawing copies as extra equipment.
- [x] Add native Commands/Design objects modes, normalized multiword matching,
  grouped results, bounded rendering and exact accessible IDs. Commands stays the
  default mode; recent choices are bounded to eight IDs for this session.
- [x] Reveal exact physical results through the existing Find in explorer action;
  open sheets through captured canonical editor activation. Preserve original
  revisions through preparation and reject pending/stale/foreign/definition scope.
- [x] Preserve query/selection/camera on browsing/cancel, IME/native keys and
  detached-callback lifetime guards. See
  [ADR 0141](decisions/0141-current-project-design-search.md).
- [x] Execute browser acceptance (2026-11-22): all 310 frontend/browser checks,
  full Rust and desktop gates pass. Physical native/other-platform interaction
  remains separate; R8 multi-project search and durable recent preferences are
  outside this bounded delivery.

### Corrected wire editing scope: real section deletion and open-end intent

Status: selection and reviewed electrical cuts implemented (ADRs 0149/0150); intentionally-unconnected directives remain planned. Clarified 2026-11-23 after ADR 0148.

The earlier Remove segment operation is now named Collapse section: it reconnects a dogleg and remains geometry-only. The distinct Delete operation on a selected section now implements a reviewed real electrical cut (ADR 0150).

Deleting the upper horizontal section of an inverted-U wire must leave both surviving sides in place, with a real electrical break and two floating ends at the removed section's original vertices. No replacement leg is generated. Dragging a surviving section continues to preserve its neighboring connections until an explicit delete/disconnect operation changes them.

A conductor is one physical continuous wire/core in ECAD, rather than an arbitrary graphical net. An interior cut therefore needs separate physical conductor identities and routes for surviving pieces. Preserve attached outer terminal identities and unaffected geometry. Review numbering, physical properties, cable/core assignments, pair/screen coverage, selected part mappings, pinned ownership and every other view of the original conductor. Do not retain electrically connected endpoints behind a graphical gap, duplicate a wire number, or silently put two disconnected pieces into one continuous cable core. Cable construction changes require an explicit mapping review; cable overview floating ends remain separate from individual-core attachment intent.

An explicit intentionally-unconnected directive belongs to an actual free conductor end (conductor identity plus A/B) or unused terminal identity. Its X-like drawing symbol projects that state at the corresponding endpoint/terminal placement; it is not a coordinate-only decoration or a global DRC waiver. An unmarked open end remains unresolved. Deleting a segment never adds this directive automatically. Reconnecting clears or explicitly resolves the directive; a connected terminal/end cannot retain a contradictory no-connect declaration. Explanatory notes may accompany intent without replacing its typed state. Drafts with both wire ends free need independent end intent.

Current project diagnostics are completeness information, not a complete DRC engine. Add explicit unresolved/intentional states and preserve them in reports so later electrical rules can distinguish genuine wiring decisions from omissions. A directive suppresses only the corresponding unconnected finding; it cannot suppress shorts, invalid references, ownership conflicts, incompatible cable mappings, or other findings.

Delivery tasks:

- [ ] Persist typed endpoint/unused-terminal intent with validated application commands, exact undo/redo, strict migration and reusable-body ownership semantics. Existing open ends migrate as unresolved; never infer intent from old free ends or nearby artwork.
- [ ] Expose Mark intentionally unconnected / Clear directive through the shared action registry, inspector and endpoint context menu; render identity-bound symbols and protect text/IME input.
- [x] Add direct segment picking/highlighting as a transient captured route/revision sub-selection, distinct from whole-route selection: first click whole path, subsequent clicks individual sections, Escape whole path. Horizontal, vertical and diagonal picking is implemented (ADR 0149).
- [ ] Extend direct manipulation to diagonals with explicit exact-coordinate movement constraints.
- [x] Implement Delete segment as a reviewed electrical cut: preserve surviving geometry, create independently identified pieces, retain the original A-side cable/core assignment, leave the new B-side unassigned, and explicitly review numbering/all-view route removal. One exact undo transaction; Collapse section remains separate. See ADR 0150.
- [ ] Integrate diagnostics and physical/continuity/report navigation with intent. New cut ends remain unresolved until the user adds directives explicitly.
- [ ] Verify the illustrated U-shaped cut, first/last/sole-section removal, both-free pieces, reconnect/clear intent, stale sub-selections, other views, cable mappings, pinned ownership, persistence and exact undo/redo through real Rust-backed browser workflows.

## Floating wire drafting follow-up (2026-11-23)

- [x] Start the Wire tool in empty space, with optional real-pin attachment and a compact toolbar rather than a required endpoint dialog.
- [x] Finish floating with Enter/double-click; retain real conductors and independent optional A/B terminations.
- [x] Hover and drag a free-end grip, release into ordinary click routing, preserve identity and exact undo, and cancel the whole extension with Escape.
- [x] Keep cross-view electrical attachment in the explicit all-view endpoint review; ordinary floating extension is view-local.
- [ ] Add intentional no-connect directives and fuller DRC integration (separate from accepting unresolved floating drafts).

Verified 2026-11-23 on macOS/aarch64 with the full Rust gate, 359 UI checks, desktop checks and a native debug build. See ADR 0151 and the implementation checklist for the detailed evidence and limits.

## Explicit wire joins follow-up (2026-11-23)

- [x] Distinct pulsing pin, floating-end and section targets; reduced-motion and blocked-target feedback.
- [x] Compatible end merges create one continuous wire, preserving an allocated core's identity when present.
- [x] Standalone T branches create real reusable junction dots and independently identified physical pieces.
- [x] Compact captured review, explicit Finish, cancellation, closed previews and exact history.
- [ ] Cable/splice assembly policy for allocated-core mid-span taps and multi-view join reconstruction.

Verified 2026-11-23 on macOS/aarch64: full Rust gate, 363 UI checks, desktop checks and a rebuilt native executable. See ADR 0152 and the implementation checklist for detailed coverage and limits.


## Direct undoable edits follow-up (2026-11-23)

- [x] Audit confirmation-only screens versus necessary input, mapping and external-lifecycle decisions.
- [x] Hide numeric controls throughout object/route dragging; expose explicit object/group **Move precisely…**, retaining M and shared action dispatch.
- [x] Directly complete clicked wire joins and selected-section Delete, preserving closed proposal validation and exact undo.
- [x] Remove surplus-cell acknowledgement and Make local / Forget ancestry confirmations.
- [x] Replace mandatory Preview → Apply clicks in numbering/junction/bridge/cable/mapping forms with automatic preview and latest-proposal Apply. Keep necessary input and ambiguous mappings explicit. Subsystem/template adoption and direct bridge removal/section collapse are also delivered in ADR 0154.
- [ ] Complete physical native interaction and other-platform acceptance.

See [ADR 0153](decisions/0153-direct-undoable-edits-and-explicit-precision.md) for the complete audit/dispositions. Verified on macOS/aarch64 with the full Rust gate, 365 UI checks, desktop checks and an offline/locked native debug build. Detailed verification is recorded in the implementation checklist.


## Automatic form previews follow-up (2026-11-23)

- [x] Automatic numbering, junction, bridge, cable grouping/spares/construction and part-mapping comparisons with one Apply that drains current validation.
- [x] Preserve exact raw values/drafts, compose/dirty/mode guards, explicit mappings/transfers/route dispositions and accepted-unverified policy.
- [x] Automatic subsystem/template revision comparisons; retain symbol adoption's existing automatic preview and explicit revision/mapping choices.
- [x] Direct Remove bridge and Collapse section with the same validated commands and one-step history.
- [x] Add delayed-preview, latest-value Apply, duplicate-click, composition, replacement/cancellation and exact undo coverage.
- [ ] Physical native interaction and other-platform acceptance remain separate.

See [ADR 0154](decisions/0154-automatic-form-previews-and-single-apply.md). Verified on macOS/aarch64 with 370 UI checks, the full Rust gate, desktop checks and an offline/locked native build. Detailed evidence and platform limits are recorded in the implementation checklist.

## Cable and core library slice (2026-11-23)

- [x] Separate generic reusable cable type/count from manufacturer declarations and physical project occurrences.
- [x] User-created nested categories, scoped search/tags and meaningful named key/value fields.
- [x] Cable explorer with category tree, results and selected exact-revision details.
- [x] Optional manufacturer/part/source descriptions and embedded validated reference photos.
- [x] Independent durable versioned library, immutable body history, soft Remove/Restore and pending/conflict/lifecycle guards.
- [x] Exact-revision name/count copy into the existing cable/core review; explicit endpoints, real free cores and one-step project undo.
- [ ] Per-core identity/attributes, copied-versus-pinned provenance and explicit type instantiation/adoption, per [cable library plan](cable-library.md#next-core-editing-slice).
- [ ] Native detached browser, catalogue exchange/external roots and physical native/other-platform acceptance.

See [ADR 0155](decisions/0155-generic-cable-library-and-core-count-presets.md). Verification is being recorded in the implementation checklist.

## Desktop identifier audit

Source review of the desktop UI and bridge projections on 26 November 2026. The findings below cover IDs rendered in ordinary workflows, including text read on hover or by assistive technology. They are pending UI changes. The [design specification](ui-design-specification.md#object-labels-and-validation-messages) defines the rule for future changes.

| Priority | Surface and finding | Proposed display |
| --- | --- | --- |
| 1 | **Wire endpoint and cable reviews.** Endpoint review prints the conductor ID in its heading. Cable forms append IDs to cable choices, expose core IDs in checkbox names and show IDs in structure and change summaries. The shared terminal label used by cable review and hierarchy projections appends the ID even when the terminal has a designation. [Endpoint review](../apps/desktop/src/editors/sheet/termination-tool.ts#L78), [cable review](../apps/desktop/src/editors/sheet/cable-tool.ts#L144), [terminal label projection](../crates/ecad-bridge/src/termination_rows.rs#L97) | Wire number or endpoint pair, cable designation and core mark, and device designation with terminal number. Use sheet or view names for route dispositions. |
| 1 | **Electrical tools and hierarchy.** Connection-label pickers append device, terminal and connection-label IDs. Installed bridges, cable pairs/screens/bonds and connector-profile contacts append IDs to labels or accessible names. Hierarchy selectors and rendered nodes show target IDs or composite keys. [Connection-label controls](../apps/desktop/src/editors/sheet/connection-label-controls.ts#L87), [installed bridges](../apps/desktop/src/editors/sheet/terminal-bridge-tool.ts#L113), [cable structure](../apps/desktop/src/editors/sheet/cable-structure-controls.ts#L99), [contacts](../apps/desktop/src/editors/sheet/connector-profile-controls.ts#L116), [hierarchy selectors](../apps/desktop/src/editors/sheet/hierarchy-layout-controls.ts#L53), [hierarchy canvas](../apps/desktop/src/editors/sheet/hierarchy-render.ts#L87) | Use designation and subsystem path for devices, an authored name or contact number for contacts, and local labels with member-terminal or core summaries for bridges and construction elements. Name linked sheets and interface ports. |
| 1 | **Errors outside the routing-specific formatter.** The shared action boundary passes dispatch errors through to the bridge message, which the frontend can display verbatim. The wire and segment entry requests still debug-format some disabled reasons. [Action dispatch](../crates/ecad-bridge/src/controller.rs#L377), [segment entry](../crates/ecad-bridge/src/route_segment_requests.rs#L88), [transport](../apps/desktop/src/bridge/transport.ts#L47) | Convert typed failures and disabled reasons at their presentation boundary. Include a named target and a recovery instruction when available. Check actual failure paths as each workflow is cleaned up. |
| 2 | **Explorer, context menus, and Locate on Drawing.** The explorer and context-menu headings put raw IDs in hover titles. The drawing destination picker adds target, sheet and view IDs to tooltips, and target and sheet IDs to its accessible name. [Explorer](../apps/desktop/src/electrical-tree.ts#L28), [context menu](../apps/desktop/src/workspace/electrical-context-menu.ts#L108), [drawing destinations](../apps/desktop/src/workspace/object-navigation.ts#L144) | Use the object name, subsystem path, sheet number and title, and placement information. Use the same wording visually and in accessible descriptions. |
| 2 | **Design Search and precise movement.** Design Search deliberately shows collision-safe ID suffixes and exposes full IDs in accessible text. The move-reference picker shows a raw ID suffix. [Search results](../apps/desktop/src/workspace/command-palette.ts#L202), [search decision](decisions/0141-current-project-design-search.md#projection-and-scope), [move-reference picker](../apps/desktop/src/movement.ts#L162) | Display names with subsystem, sheet, endpoint or object-type context. For indistinguishable results, use a local ordinal and highlight the exact result. Preserve captured identity and existing exact lookup when revising presentation. |
| 2 | **Trace and BOM.** Trace members and BOM controls put IDs in hover text. Some expanded BOM mapping lines show terminal or part-core IDs without the labels needed to check the mapping. [Trace rows](../apps/desktop/src/workspace/connection-trace-panel.ts#L134), [BOM controls](../apps/desktop/src/workspace/bom-panel.ts#L145), [BOM mappings](../crates/ecad-bridge/src/bom_rows.rs#L55) | Use terminal designations, manufacturer contact labels and core marks in mapping lines. Use device/cable designations and occurrence context for cross-probing. |
| 3 | **Template and subsystem revisions.** Template choosers and review screens show definition, revision, variant and composite assignment keys in routine choices or comparisons. Subsystem revision change summaries include raw changed-object IDs. The template navigator and field inspector also render internal identities. [Saved template chooser](../apps/desktop/src/shared/controls/saved-template-chooser.ts#L34), [template review](../apps/desktop/src/workspace/template-revision-dialog.ts#L165), [subsystem revision review](../apps/desktop/src/editors/sheet/subsystem-adoption-tool.ts#L217), [template navigator](../apps/desktop/src/editors/template/template-navigator.ts#L53), [template fields](../apps/desktop/src/editors/template/template-fields.ts#L76) | Use source, template/definition name, published revision label, variant or paper size and scope. Show changed object names from the corresponding before/after snapshot and keep exact revision keys in the selection and commit payloads. |
| 3 | **Symbol library history.** The revision tree falls back to a shortened revision key when a saved revision has no display number. [Symbol revision rows](../apps/desktop/src/editors/symbol-library/library-tree.ts#L193) | Use the revision number when present, with source and publication or history position to distinguish legacy entries. |

The sheet Properties inspector and the recent routing messages provide examples to reuse. Junction creation already puts exact identifiers in its operation details and presents readable choices in the main form. Bridge payloads, option values, DOM keys and authored engineering references are outside this presentation audit. Standalone CSV and file exports, operating-system accessibility output and platform-specific native error dialogs were outside this review.
