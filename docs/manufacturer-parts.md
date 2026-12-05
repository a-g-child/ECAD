# Manufacturer parts

R6 has project-local device/connector parts with bounded desktop authoring, plus captured cable-part mapping. It supports generic-first design, immutable offline declarations, independent requirements, explicit terminal maps, closed application previews, exact command history, and a revision-bound device BOM/CSV. No manufacturer data is supplied. The reusable cross-project catalogue is described below.

A part reference combines definition and immutable revision identities. Manufacturer, order code, provenance/source text, classification, optional connector interface and identified terminal declarations belong to that revision. Equal references cannot acquire different content. Order codes and printed contact identifiers are display data, never identity keys. A project bundles sources for offline reopening; bundling an unused source adds no physical object.

Occurrence requirements belong to the existing real device independently of its selected part. Classification, connector family/keying/contact gender, terminal roles, voltage demand and current demand are explicit. Roles currently distinguish passive, signal, supply, return, protective earth and shield. This bounded comparison uses exact integer millivolts and milliamperes. Source capacities must be positive; an explicit zero demand is permitted. A missing demand or capacity is unknown, not zero or unlimited. Connector interface equality describes the chosen component requirement, not automatic mate discovery.

Selection maps every part-local terminal identity explicitly to one distinct real terminal of that exact device or to an explicit spare (`None`). For a checked contact declaration, every real device terminal must occur exactly once. Catalogue-only parts with no checked contacts may be selected as explicitly Unverified; their informational connection references do not establish electrical capabilities. No matching by contact count, printed numbering or geometry occurs. Extra physical contacts may be spare; selecting a part never creates, removes or rewires electrical terminals, conductors, routes or drawing labels. Schematic connector profiles and footprint geometry remain independent.

Malformed maps and missing references reject before mutation. Kind, interface, unsupported role and exceeded rating mismatches are hard failures. Missing modeled declarations produce typed findings. An assignment must explicitly accept unverified data before committing such findings; this never suppresses findings or upgrades the report status. “Checked declarations” means only that all modeled declared values satisfy requirements. It is not a verification of provenance, environmental derating, regulatory compliance, mating suitability or engineering safety.

Application previews capture the complete candidate, source body and explicit map at their original session revision. Commit uses a single normal document command batch. Unassigning can retain requirements; unused bundled sources remain until explicit removal. Source removal rejects while selected. Undo restores exact source and occurrence state; late batch failures roll back coherently. Real pinned instances require Make local before requirements or selection can change. Historical ancestry remains, and repinning requires exact source part state. Reusable electrical sources now carry declarations and source-owned states through explicit headless instantiation/adoption; see the reusable-state contract below.

`DeviceBomReport` counts actual device occurrences once, including unassigned devices, by exact IDs. It retains requirements, complete maps, source revisions and all compatibility findings. Drawing copies and unused bodies do not add rows. Quantities group exact selected part revisions; unassigned rows remain explicit. This is a device-only report: cable assemblies, cable parts, accessories, prices and procurement are not included. CSV exports identity, scope, designation, exact selected revision and status/findings; the report API retains the detailed map. Current-value CSV rejects stale sessions/revisions, even after undo or reopening equal values. Historical export is an explicitly separate encoder. Generated reports/CSV are never authoritative project fields.

Project v29 adds a strict device manufacturer-parts envelope; v30 adds the cable-part envelope described below. IDs, voltage and current use strings in storage. Older documents without part data retain their earliest compatible envelope and canonical encoding. Downgraded envelopes, unknown fields, duplicate sources/states/contacts, invalid enums and invalid ownership reject. Part-bearing reusable electrical bodies use v9/library v7 and require project v31; projects without these bodies retain earlier compatible envelopes.

## Desktop mapping review

The symbol/MFP mapper contains a target symbol, an MFP choice with **Browse MFP
library…**, and Automatic/Custom mapping. Browse shares the library’s category
tree, column filters, search and list/thumbnail views, and returns a selected exact
revision. Cancel preserves the current selection and mapping. Schematic browsing
uses captured catalogue metadata and never edits or re-queries the library. A schematic or symbol-library target is fixed and shown
as readable text. The generic entry point selects a placed symbol. Requirements,
source authoring, BOM and diagnostic lists have their own owners and are absent
from this dialog. MFP authoring remains in the manufacturer library.

Existing occurrence bindings take precedence; otherwise a saved library map for the
exact pair is reused, including Custom intent. New pairs use unique exact reference
strings automatically, including catalogue-only connections. `01` and `1` remain distinct. Custom reveals compact two-sided lists
supporting click, keyboard or drag links. Switching modes retains the custom draft.
Every symbol pin needs a distinct connection; unused MFP connections are allowed.
The application composes pins through existing real-terminal bindings, preserves
undrawn terminals and refuses assignments requiring a separate topology edit.

Unknown electrical data stays Unverified in reports without a mapper acknowledgement.
Known incompatibilities still reject atomically. Unassigning preserves requirements
and unused bundled sources. Source-owned devices require Make local separately.
Projects using reference assignments save v36 snapshots of exact source identities,
connection references, terminal bindings, mode and links for offline reopen. Legacy
physical mappings retain Custom intent when composed into this interface; missing
catalogue evidence is not invented. Closed previews, ordered drafts, IME protection,
original revisions and exact command undo remain in force.

The native close/quit and chooser revision guards treat the review as unfinished work, and other project tools, undo, save and editor switching are blocked until it is finished or cancelled. Commit uses the registered action and one application command batch. Invalid/stale/replaced proposals preserve document history; cancellation commits nothing. See [ADR 0110](decisions/0110-captured-manufacturer-part-mapping.md).

Standalone BOM views and guarded CSV exports are now implemented below. Remaining slices: cable manufacturer catalogues, external exchange/import formats and shared network publication. Saved symbol mappings now support automatic default manufacturer assignment on new device placement. Hosted catalogues, purchasing and automatic substitution remain outside the initial scope. See [ADR 0109](decisions/0109-project-local-manufacturer-parts.md).

## Desktop bills of materials and current exports

Reports, command search and Review → Bill of materials open device or cable BOMs.
Actual occurrence rows remain separate from the expandable quantities table,
which groups only exact selected part revisions. Unassigned generic equipment,
unverified findings, empty cables and free-ended spare cores remain visible;
unused source bodies and drawing copies add no equipment. Cable counts are
assemblies, not purchase lengths. Checked declarations retain their existing
bounded modeled-data meaning.

Each row exposes its exact source, mapping/findings and captured Inspect action.
Pending fields block navigation and export without completing them. A document
edit makes the report stale and disables its links/exports until Refresh; a
different project requires a new report. The three explicit formats are device
BOM CSV, cable BOM CSV and cable core mapping CSV. They reuse current-value
encoders, one-shot export tokens, native destination/client guards and browser
downloads. Historical encoder APIs remain headless; stale views cannot export
current values by silently recapturing a newer project. Existing device-inventory
CSV remains a separate classification/terminal report. See
[ADR 0147](decisions/0147-actual-occurrence-bom-views-and-current-exports.md).

## Cable parts: headless core

Cable declarations are separate immutable bodies using the same exact manufacturer reference namespace as device parts. A reference cannot name both kinds in the current project catalogue. Each body declares 1–256 identified physical cores, supported roles, optional positive voltage/current capacities, optional exact nominal areas and optional complete pair/continuous-screen coverage. Manufacturer core references are explicit mapping labels, not assertions about project physical marks or colours. Those source identification/material fields are outside this first contract.

Each physical core maps bijectively to one actual member of the exact real cable. Spare physical cores need actual project conductors, with free ends represented normally. There is no `None` mapping, inferred correspondence, automatic core creation or extra physical object represented only by a source body. Empty generic cables remain valid, unassigned report rows; explicitly create any required actual cores through the existing cable workflow before selecting a part.

Independent role and voltage/current requirements use real conductor IDs. The existing real conductor nominal-area field supplies exact area intent; selecting a part neither copies source values nor creates another area owner. Compare integer millivolts/milliamperes and exact square micrometres. Explicit zero demand is allowed, positive source capacities are required, and absent demand/capacity/area stays unknown. Source nominal area must equal a known real physical area; this is equality checking, not conductor sizing.

Complete construction declarations compare unordered mapped pairs and a multiset of continuous-screen coverage sets. Duplicate-coverage layers retain their multiplicity. `None` means source construction is unknown; an explicit empty declaration requires no actual pair/screen records. Existing project construction is authoritative intent, so differing declared groups reject and must be addressed by an explicit separate construction edit. Source coverage does not remap project pair/screen IDs, create bonds, establish source-layer correspondence or infer screen termination. Bonds and actual A/B ends remain unchanged.

Project mutators reject cable membership/removal, replacement, construction or real-area edits that would invalidate accepted selections or leave requirements orphaned. Unassigning can retain independent requirements; clearing all part state explicitly permits removal/regrouping. Source-owned cables require Make local, preserve historical ancestry, and cannot repin with part state that differs from the source. Reusable source bodies support cable catalogues/states through explicit headless instantiation/adoption.

Closed `CablePartPreview` proposals capture the original revision and exact source/map, commit through `Document`, and support atomic rollback and exact undo. `CableBomReport` observes actual assemblies once, retains real members/attached and free ends, exact mappings, source bodies, pair/screen/bond intent and findings. It keeps unassigned and empty assemblies; unused sources, reusable definition bodies and drawing copies do not add rows. Quantities count assemblies, not material purchase lengths. Device-only BOM behavior is unchanged.

The cable inventory CSV retains all assemblies. The core-mapping CSV retains actual members and marks empty cables with an explicit `empty_cable` placeholder without inventing a conductor. Real physical marks/areas and part references/areas remain distinct fields. Each mapped-core row retains the exact part definition/revision and the owning assembly status, so it can be identified without a separate inventory file. Current-value encoders reject stale or different-session reports, including after undo/reopening equal values; explicitly historical encoders preserve captured data. CSV/report data is never authoritative project storage.

Project v30 stores strict cable sources, independent requirements and complete maps. All IDs, capacities and square-micrometre areas use strings. Older documents retain earlier compatible canonical envelopes. Downgraded/null envelopes, duplicate identities/maps/requirements, unknown fields and lossy numeric values reject. Part-bearing electrical-body v9/library v7 require project v31; earlier content retains older envelopes. Captured desktop cable mapping is described below; captured desktop adoption is described below, while catalogue publication/import and richer material/identification/length checks remain pending. See [ADR 0111](decisions/0111-explicit-cable-part-core-mapping.md).

## Desktop cable-part review

Edit → Cable part mapping… and command search use one unbound/remappable action. Select an actual cable and an existing immutable source, New local part declaration, or Unassigned. The review includes empty generic cables and real free-ended spare cores. Actual marks, exact nominal areas, ordered attached/free ends and pair/screen/bond descriptions remain read-only; use the existing physical/cable workflows outside this review to change that intent.

Author source metadata and physical core references independently of real-core requirements. New source cores start without roles, ratings, area or mappings. Enter exact voltage/current integers and decimal mm² area; no float conversion or source-value copying occurs. Source pairs explicitly choose two part-core identities; each source screen layer explicitly selects coverage, retaining identical-coverage layers. Mark construction declared only when both lists are complete; declared empty means no groups, while unknown construction stays unverified. These controls never create actual cores, pairs, screens or bonds.

Map every source core explicitly to a distinct actual member, including actual spare conductors; there is no unmapped-core option. Preview shows before/after selection and typed role/rating/area/construction findings with real/source references. Hard mismatches block Apply, and accepted unknowns remain visible and Unverified. Existing sources are read-only. Pinned targets show a Make local restriction. The current cable BOM lists actual assemblies once, including empty/unassigned cables; quantities are not purchase lengths.

Unassigned preserves independent requirements. Clear part selection and requirements is an explicit form edit that still requires Preview/Apply; it retains catalogue bodies and all real conductors, physical fields, topology and geometry. This permits subsequent regrouping through the existing cable workflow. Source core deletion retains invalid group references rather than matching a new core by name or position; fix/remove those references explicitly.

Raw drafts, accepted proposals and original revision stay outside project storage/history. Ordered draft updates revoke tokens; webview reload restores exact unfinished values and requires a fresh preview. Apply/Cancel drain queued drafts. During composition text remains enabled, structural buttons and action shortcuts are suppressed, and Ctrl/Cmd+Enter/Escape act only outside composition and pending work. Native lifecycle/chooser protection and other-tool exclusion include the cable review. Cancellation commits nothing; failed/stale/replaced proposals preserve history. This is live-process recovery, not durable application-exit recovery. See [ADR 0112](decisions/0112-captured-cable-part-authoring.md).

## Reusable source state and explicit adoption

Headless electrical revisions can include both part catalogues and independent device/cable requirements and selections. Materialization remaps only real electrical identities. Exact manufacturer revisions, part-local contact/core identities, explicit device spares, actual spare conductors, construction declarations and unknown acknowledgements remain unchanged. Each occurrence has independent real state; source bodies and unused catalogues add no physical BOM rows.

Pinned requirements/selections must exactly match the remapped source, including absence. Changes require Make local; ancestry remains historical and repinning requires exact correspondence. Explicit adoption replaces only the selected occurrence's source-owned state and exposes catalogue/state changes even when topology is unchanged. New source bodies are bundled without changing existing ones. Undo removes precisely the catalogue bodies introduced by that adoption and restores exact prior state, IDs and occurrence parameters. Other pins and preexisting catalogues remain unchanged.

Part references cannot identify conflicting bodies or different declaration kinds across the active catalogue, bundled subsystem revisions or a shared library. Publication/recommendation is independent of project adoption. Part-bearing body v9/library v7/project v31 storage is strict and supports offline reopening. Earlier content keeps its compatible canonical envelopes. Captured desktop subsystem adoption now reviews already bundled revisions; catalogue workflows and local-variant merge remain extensions. See [ADR 0113](decisions/0113-reusable-electrical-part-state.md).

## Desktop subsystem adoption

Edit → Review subsystem revision… captures one real pinned occurrence and exact same-lineage revisions already bundled in the project. The current revision is initially selected; no latest/default recommendation is inferred. Local variants show their historical ancestry and remain read-only. Preview shows added/removed/modified source values, part declarations, independent requirements and explicit maps, plus affected real occurrence compatibility, retained identities and wire-number effects. Unknown acknowledgements stay visible. Generic/empty cables remain physical report observations.

Conflicting interfaces or other core validation failures keep the source comparison visible and disable Apply. Resolve external references outside the review. A successful preview captures its exact mapping at the original revision; Apply commits that closed proposal through one registered action/transaction without allocating another mapping. Undo restores exact state/catalogue history and other occurrences retain their pins. Submitted choices recover after live webview reload with a fresh-preview requirement; this is not durable recovery. Native lifecycle/chooser guards, tool exclusion, replay protection and IME controls apply. Source import/publication/placement, local merge and multi-occurrence desktop adoption remain extensions. See [ADR 0114](decisions/0114-captured-subsystem-revision-review.md).

## Reusable manufacturer library

**Library → Manufacturer parts**, **Edit → Manufacturer parts library…** and command search open the independent, resizable three-pane catalogue. Native storage is `manufacturer-parts.json` in application configuration; it is shared across projects on this installation. Browser workflows use an isolated catalogue next to the harness project. No manufacturer data is supplied.

Search manufacturer, series, order code, description and provenance; filter Devices, Connectors, Removed parts or Project declarations and a manufacturer-specific series, and sort by manufacturer, series, order code or classification. Inspect every exact revision, including contact roles and exact integer capacities. New manufacturer part, Duplicate part and New part revision start explicit drafts. Publish freezes a new immutable body; historical bodies remain read-only. Publish project declaration preserves the exact bundled body and identity. Remove/restore hides a whole lineage from new imports without deleting revisions or changing existing projects.

Search results and preview cards show **one entry per part definition**. The **Manufacturer part revision** selector above the picture exposes every revision of the selected item, newest first. A chosen matching revision stays visible; otherwise results use the newest matching revision. Searching an old series, model or order number still finds its part without showing all revisions as separate results. Opening the library initially selects the newest revision of the first part family. Selecting an older revision updates the result, fields and reference picture; Edit creates a new revision from that exact body. Pending edits and image imports lock revision selection. Distinct duplicate definitions remain separate even when their names match. Browsing revisions does not change any project pin or mapping. This follows the symbol and cable library inspector selectors.

Manufacturer, order code (the manufacturer's part number) and declaration source are required to publish. New manual declarations start with **Manual entry** as their source; replace it with a datasheet or catalogue reference when appropriate. A failed publication names and focuses missing fields while retaining the form. Declaring a connector interface requires family and keying; leave the interface undeclared when those values are unknown. Ratings and physical contacts retain the existing validation contract.

**Catalogue reference** adds an optional Series and one PNG/JPEG reference picture. The picture is embedded, limited to 4 MiB/4 megapixels, and remains available if the original file moves. New revisions and duplicates copy these fields; changing/removing a picture affects only the new revision. Search/filter choices keep manufacturer and series together to distinguish equal series names. The catalogue shares the existing image-table bound of 64 unique assets/24 MiB encoded; identical pictures are stored once across revisions. Failed imports retain the previous picture and fields, and publication/closing wait for picture validation.

Series and reference pictures are library-only information. They do not become checked electrical requirements, drawing assets, BOM fields or project-bundled declarations. The library freezes them with each exact revision and preserves them through reload and project Undo. Plain catalogues retain canonical v1 storage; catalogues with reference information use a strict v2 details/asset envelope. Earlier catalogues reopen without modification, while downgrades, changed historical metadata, foreign references, missing/corrupt images and unknown fields reject. Projects keep their existing schema.

**Add part to project** bundles the exact selected revision through a normal undoable command. It does not assign a part, create equipment, copy requirements, map contacts or change drawings. Use Electrical → Parts → Device for the existing independent requirements and explicit terminal/spare mapping review. Projects retain offline bodies and remain pinned when the catalogue gains another revision. Project Undo removes an unused imported body while leaving the reusable library intact.

Publication uses an observed location/content version, shared cooperative writer lock and staged replacement. Conflicting writes, malformed data and retained locks preserve the observed catalogue and unfinished form. Revert releases unfinished input; Reload explicitly observes external changes. Native close/quit and choosers protect unfinished catalogue fields. Webview reload retains the interrupted-field guard and offers Revert; exact draft values are not recovered. Publication is outside project undo. Native desktop opens one detached modeless manufacturer window; browser hosts retain the in-app catalogue. User-defined categories, recommendations, catalogue-driven placement, cable manufacturer declarations and external catalogue exchange remain extensions. See [ADR 0157](decisions/0157-reusable-manufacturer-library.md).

## Detached desktop window

**Library → Manufacturer parts**, Edit and command search open or focus a separate manufacturer window, matching symbols and cables. Move it beside the drawing or onto another display. Its bounds are remembered independently and clamped to the available monitor work area. Reopening an existing window preserves unfinished fields, search, tree scope and selection.

The window shares the main Rust controller; it never loads a second project. Its authenticated role permits manufacturer operations, reference-picture imports and read-only symbol choices for the default-symbol picker. Publication/import requests retain the current captured main context, observed catalogue token, page identity and globally allocated input order. Stale or busy destinations reject without discarding fields. **Add part to project** bundles the exact chosen revision into the shared project and reconciles the result in the drawing window. The catalogue stays open. Queries do not broadcast refreshes back into themselves, and read projections never replace unfinished edits.

Native close and quit protect unpublished catalogue fields. Publish or Revert before closing; a webview reload keeps the existing interrupted-edit guard. The browser fallback still protects its in-app workspace and returns focus on close. This hosting change does not alter publication schemas, exact project pins, mapping or undo ownership.

## Catalogue organisation and linked representations

The manufacturer list now uses the same `CatalogueGrid` controls as cable and symbol lists. Manufacturer, Series, Model, Part number, Connections and Revision are initially visible. Choose visible columns, drag/right-click headers to reorder, resize/reset widths, sort or type per-column filters. Visibility, order and widths persist as workspace preferences (`ecad.manufacturer-columns.v1`), independently of published part data. Optional columns include internal identifiers/details, supplier information, datasheets, default symbol, 2D/3D references and provenance.

The sidebar is a **category → manufacturer → series → model → part tree**. Select Devices, Connectors, Project declarations or Removed parts, then any child to scope results to its descendants. All parts resets that scope. Search reveals matching branches; counts represent distinct definitions, including historical matches, rather than counting every revision. Blank family/model data uses No series/No model. Arrow keys and Home/End navigate the tree; Enter selects a scope. Pending edits lock tree navigation. There is no separate series selector.

Column predicates combine with **AND**, global search and the selected tree scope. For example, Manufacturer = a maker, Series = a family and Connections = a count narrow results together. Matching remains case-insensitive text containment. Use the small **×** in a column input or its labelled filter chip to remove only that predicate; Escape clears the current input. Sorting/reordering retains other filters; hiding a filtered column removes that column's filter. The shared symbol and cable controls have the same behaviour. Filter chips remain visible and removable in thumbnail views. Filters are session presentation state and do not mark parts or projects as edited.

**List view** and **Thumbnail view** provide searchable table and preview-grid presentations, matching the symbol catalogue controls. Cards show the displayed revision's embedded picture or connector/device placeholder, manufacturer, series/model, part number and revision. Search, tree scope and column predicates apply in both views. Switching views retains the selected revision, sort and table preferences. Arrow keys and Home/End browse preview cards; unfinished edits prevent selecting another part in either view. The view preference (`ecad.manufacturer-library.view`) survives reload, independently of document/library data. Embedded thumbnails load lazily; reference links and CAD models are not fetched to generate previews.

The inspector starts with a reference-picture slot. Compact Add/Replace and Remove buttons overlay its upper corner; when empty it shows a device or connector placeholder matching the part classification. Reference pictures retain their existing embedded-image contract. The **Properties** section below can be collapsed while the picture remains visible. Its expanded state belongs to the current workspace, not the published part. Starting an edit or focusing an invalid field opens the necessary section.

Select an existing revision and choose **Edit manufacturer part** to unlock its fields. **Publish part revision** saves the changes as a new revision of that part; existing revisions and project assignments remain pinned. **Revert part fields** discards the edit. The same Edit action on a project-only declaration starts an independent reusable copy; the bundled project declaration is unchanged. Removed parts must be restored before editing.

Properties groups manufacturer, series, model and manufacturer order number together. Internal identification records an organisation's own part number and details. Datasheets and supplier rows retain separate labelled links, supplier order codes and notes; no prices or availability are inferred. Compatibility declarations are a separate optional advanced section, preserving all existing role/interface/rating checks.

**Number of connections** is available for every supported part class. Blank is unknown; zero is explicit. A known count has stable catalogue reference rows with printed identifiers and free text such as **1 — 24V**. Shrinking/regrowing a draft retains the surviving reference values; duplication creates independent reference identities and new revisions preserve them. These are catalogue/mapping notes, distinct from the existing checked physical-contact declarations and real device terminals. They never create wiring, infer ratings/roles, match by position or silently change an accepted electrical assignment.

A part can retain an exact **Default symbol** reference with its last-known engineering label. Choices come from observed project/library symbols; removed/unavailable references remain labelled when already selected. Saving a default does not place, import or replace a sheet symbol. Additional typed symbol, **2D CAD drawing** and **3D model** references are fixed to the part revision. In particular the 2D link is constant for that part, not an occurrence/sheet override. Locations may be web/file references, relative paths or exact `ecad-symbol:` references. These links are retained reference information; the CAD resources are not embedded, fetched or rendered by this slice.

On a sheet, right-click a symbol and choose **Manufacturer part mapping…**. The existing action captures that symbol's real device. Select a project or catalogue MFP; matching reference pins map automatically. Custom enables explicit reference connections. Applying bundles the captured exact electrical declaration and mapping in one normal project transaction; the current symbol, its pin-to-terminal representation and all routes remain unchanged. Undo restores the previous state and removes only a newly bundled source. Default-symbol differences never cause automatic replacement. Closed proposals retain their original body even if the external catalogue disappears before Apply. Failed catalogue lookup retains bundled choices with an advisory warning.

Structured identity/sourcing/reference information uses a strict optional **v3** catalogue record. v1/v2 remain readable and keep their canonical envelopes until the new information is used. Unknown fields, duplicate connection identities, unsupported resource kinds/URI schemes and downgraded envelopes reject. Existing published records remain immutable and project schemas remain unchanged. Catalogue information/default-symbol references are not silently converted into project requirements, drawings or BOM fields.


## Reusable symbol mappings and defaults

Use **Assign to symbol** in the manufacturer library or **Assign manufacturer part**
in the symbol library. Both use the same minimal mapper. A symbol-library target is
fixed to its captured revision; the MFP library lets you choose a symbol. Automatic
is the default for new pairs; saved legacy/custom maps reopen intact in Custom.
Apply captures the resolved links and mode, without rematching during commit.

Assigned MFPs appear beneath their symbol in the library tree. Select one to edit
its exact pair. Default manufacturer part is managed in the symbol inspector,
outside the mapper. Existing recommendations are preserved; the first assignment
may establish a default where no previous pair exists. New placements use that
default, including undrawn actual terminals; existing occurrences stay pinned.
Library v5 saves Automatic intent; legacy Custom-only catalogues keep v4 canonical
encoding. Connection labels/pinout association beneath MFPs remains future work.

Publication retains mapping history and changes no existing sheet. Part selection, exact source bundling and placement commit together, so a single undo/redo restores the complete result. Missing electrical declarations stay visibly Unverified, never inferred from reference notes. The old per-revision **Symbol reference** preselects the mapper; saved mapping recommendations control placement defaults. Fixed 2D and 3D references keep their existing ownership. See [ADR 0158](decisions/0158-symbol-manufacturer-mappings.md).
