# Desktop prototype: setup and usage

Closing the main desktop window and choosing Quit use the same project review. With unsaved project changes, choose **Save and close**, **Discard and close** or **Cancel**. An untitled project opens Save As. Cancelling the chooser or encountering a save conflict keeps the project open. A pending template, symbol, library or drawing operation shows what to finish or discard in its editor before closing.


Line styles are available in the Appearance properties for sheet paths, circles/ellipses, wire routes, symbol artwork and template outlines. Choose Solid, Dashed, Dotted or Dash-dot. On sheets, **Use default** removes the local override; **Drawing defaults and styles** sets the project fallback. Complete pending properties with Enter (Ctrl/Cmd+Enter in symbol properties) or the editor’s Apply control. Pattern changes support undo/redo and save/reopen.

A Tauri 2 desktop editor backed by the real Rust document engine. The available native host is macOS/aarch64. Chromium tests use the same bridge with temporary real project files; Windows/Linux runtime and release packaging remain unverified. See the [current checklist](implementation-checklist.md) for capability/evidence and [roadmap](roadmap.md) for remaining integration.

## Start the app

The main editor opens maximized to the available desktop area, retaining normal window controls rather than entering full-screen mode.

Install Rust 1.97+ with rustfmt/Clippy, Node 22.12+, and the host’s [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). The core, frontend and separate native host have lockfiles.

```sh
cargo fetch --locked
cd apps/desktop
npm ci
cargo fetch --locked --manifest-path src-tauri/Cargo.toml
npm run desktop
```

Initial dependency setup can require network access. Cached `npm ci --offline` and Cargo’s offline/locked checks can run locally. Development starts Vite on loopback port 1420; frontend changes reload the webview and native changes restart the host. Unsaved in-memory work has no restart recovery.

Build an embedded-asset debug app without an installer:

```sh
cd apps/desktop
npm run desktop:build -- --debug
```

On macOS, add `--bundles app` to refresh `src-tauri/target/debug/bundle/macos/ŒCAD.app`. Open that bundle to use the ŒCAD wiring cube in the Dock.

Use `npm run desktop` for day-to-day UI edits. Vite reloads the webview directly. Use the embedded build above to test the packaged frontend. Repeated embedded builds preserve timestamps for byte-identical assets so Cargo can reuse the linked host.

Routine development and test builds omit Rust debug information to reduce disk use and linking work. Debug assertions and incremental compilation remain enabled. For source-line backtraces or local-variable inspection, set `CARGO_PROFILE_DEV_DEBUG=2` for a development build or `CARGO_PROFILE_TEST_DEBUG=2` for tests. The root workspace and the standalone native host normally keep separate Cargo targets. To check their disk use from the repository root, run `du -sh target apps/desktop/src-tauri/target`. A full native `cargo clean` also removes app bundles stored under its target directory.

## Projects and sheets

Right-click a placed symbol and choose **Manufacturer part mapping…** for the same visual connection graph used by the libraries. Click or drag between a real terminal and a physical part contact; use **Contact assignments and spares** for spare contacts. Independent requirements and immutable declaration details expand below the graph. Catalogue references without checked electrical contacts are displayed read-only. Apply retains the existing drawing and wiring and supports exact undo/redo.

Startup opens an editable conveyor demonstration. File → New reviews the current session, offering save/discard/cancel as applicable, then creates a fresh unsaved project with one empty template-backed schematic sheet. Resolve a retained template draft through its own lifecycle before replacement. Save to an explicit new destination; general native lifecycle flows retain bounded guards and are not a complete recovery system.

The desktop hosts **one project at a time**. Open/Save/Save as use native choosers with observed-version guards. File conflicts and unobserved existing destinations are protected; failed operations preserve session/history. Saving does not commit Git history.

The default explorer shows project documents and ordered sheets; Electrical switches to model structure. Add sheet can choose a saved library template directly, importing the exact body and creating sheet/view in one transaction. Schematic, cover and generated drawing-list sheets are supported. Sheet drag/drop changes order within its owning document; document creation/transfer is not a complete visible workflow.

Drawing is edited directly on the paper sheet. Source coordinates, paper placement and electrical identities remain separate. Shared views remain shared. Drawing-list links open real sheet targets; capacity diagnostics require explicit additional list pages. PDF links/export are future work.

## Tabs, properties and input

One fixed-height bottom pill strip holds open sheets, one retained template draft and several retained symbol drafts. Tabs restore camera/selection; sheet tabs share project history, while drafts have independent histories. Closing a sheet tab preserves the project. Dirty editor drafts use explicit save/discard/cancel protection. Multiple template drafts, multiple desktop projects, split groups and durable workspace restoration are not implemented.

Shared panes have stable bounds and collapse controls. Contextual inspectors use Content/Appearance/Geometry/Object sections as applicable; table cells retain specialized Layout controls. Field completion captures targets/revisions and commits valid changes atomically on supported completion/selection paths. Invalid fields retain their context/error. Apply/Revert remains for explicitly staged operations. Text controls protect typing, multiline input and IME; Ctrl/Cmd+Enter completes multiline text where supported.

Menus, ribbon, context menus and command search share registered availability and dispatch. Shortcuts use the [action model](keyboard-actions.md); an unavailable host interaction can remain disabled in command search. Modifier panning, cursor-centred zoom, directional/additive marquee selection, snapped group dragging, exact origin arrangement and orthogonal transforms are available. Native hardware input still needs physical testing.

## Draw and connect

Drawing offers text, pictures, line/rectangle/path tools, device symbol placement and another representation of an existing device. Generic device placement creates real terminals; explicit complete mappings connect local symbol pins to them. Multiple representations do not duplicate equipment.

Use **Wire** to start anywhere and accept intermediate bends. Real connectors are optional; Enter or double-click finishes floating. Nearby valid connectors snap and pulse green. Finishing creates one conductor and route atomically; existing matching conductors receive an explicit review rather than a silent duplicate choice. Escape cancels transient work. Use **W** or Edit → **Route existing conductor** to choose an exact conductor first, then its real endpoint placements and bends. This creates geometry only; it selects an already-routed conductor’s existing route without editing history. Free-end/self-loop routing and missing endpoint placements are shown as unavailable.

Click a wire once for its whole path, then click it again to isolate the section under the pointer. Further clicks change the section; Escape returns to the whole path. Edit wire path opens on the chosen section. Delete/Backspace cuts that section directly, leaving surviving pieces in place with floating ends. The result reports cable/numbering/other-view consequences; one Undo restores the original wire.

Drag a horizontal/vertical wire segment perpendicular to itself to offset it. Terminal endpoints remain attached, with elbows inserted as needed; dragging the new end segments can add further elbows. Actual segment/waypoint edits now remove redundant straight-leg waypoints; no-op edits retain exact geometry. Numeric Edit wire path remains available. Its chooser marks the original selected section on canvas. Collapse section directly applies a validated shorter connected replacement with fixed endpoints as one exact undo step; required sections reject without edits. Text fields retain local Delete/Backspace. Direct diagonal editing remains follow-up work. Selecting one orthogonal route exposes interior vertex handles; dragging them adds local elbows while keeping neighboring vertices and endpoints fixed. Edit wire path also offers exact vertex X/Y coordinates. Edit → Review wire endpoints explicitly reconnects/disconnects one actual conductor end, requiring a disposition for every route across all views. Reconnect uses an existing target anchor or removes that view’s route; disconnect can retain exact geometry as a free end. Preview/Apply is one exact undo step. Geometry dragging never rewires a conductor.

File → Cables and cores (also Edit/command search) creates or edits cable designations, ordered device/subsystem overview endpoints and existing-conductor membership. Explicitly approve each transfer from another cable; source cables remain, including empty groups. The comparison automatically reviews all affected cable bodies, and Apply is one exact undo operation. Removing a grouping retains its physical conductors and all drawing geometry. New spare cores adds 0–128 real, both-ends-free conductors per Apply. Preview shows stable accepted identities; repeated previews/count changes create no document objects, cancellation creates nothing, and Undo/Redo restores exact membership/IDs. Reopening starts at zero new additions. Manufacturer/engineering fields remain future work. See [ADR 0095](decisions/0095-reviewed-spare-core-creation.md). See [ADR 0094](decisions/0094-reviewed-cable-core-assignment.md).

Delete/Backspace removes selected devices and whole wires from the electrical project and every drawing, so their tree entries disappear too. Deleting equipment also removes its connected wires and cables ending at it. One Undo restores exact electrical identities, mappings and geometry; Redo removes them again. Edit/context menu → **Remove from drawing** removes only view-local representations and touching paths, retaining equipment for another placement. Empty subsystem containers can also be selected in the electrical tree and removed with Delete from project; Undo restores their exact parent and layout. Nonempty subsystems require their contents/connections to be resolved first. Individual symbol-owned pins require the complete symbol body; pinned electrical instances remain protected. Reports derive from real electrical identities, not visible graphics. Reports → **Project diagnostics** lists valid unconnected-terminal/free-end drafts, with guarded sheet-location links and electrical inspection for unplaced objects. It requires refresh after edits. The connection table refreshes after edits; Reports → Export wire list CSV (also in the report header and command search) opens a native CSV save chooser; browser hosts download the file. A project change while choosing requires a fresh export. Cancel/failure does not save or change the project/history. Terminal/cable export controls remain headless.

## Shared grid

The bottom-right Grid toggle controls the active editor’s visual grid. Long-press or right-click opens settings; the symbol ribbon also exposes Grid…. Sheet, template and symbol contexts reuse the same implementation and retain independent workspace preferences.

In the symbol explorer, **Schematic pin grid** overlays the sheet’s wiring pitch as faint crosses centred on the symbol insertion origin. A dashed ring marks each off-grid pin contact. Select one to see the coordinates of its nearest intersection. The guide assumes the symbol origin will be placed on a sheet grid intersection. Enable **Snap pins to schematic grid** to snap individual pin placements and drags to that pitch. Alt bypasses snapping. Artwork and identifier labels use the symbol grid.

Spacing and snapping relate to the same document-space grid. Defaults are 5 mm with snapping on for sheets and 1 mm with snapping on for symbols; template snapping defaults off. Existing saved preferences take precedence. Hold Alt to bypass pointer snapping; exact numeric input bypasses snapping. Grid coincidence never creates an electrical connection.

## Template library and editor

Library → Drawing templates opens a modeless desktop explorer alongside the template editor. Select a saved revision to preview its paper, or choose **New template** to start a draft. **Save template** in the editor validates the current fields and publishes the draft to the library. The browser uses the same catalogue controls in the navigator. New/Open, Save revision, Reload library, Close/Discard and explicit Add saved revision to project are distinct operations. One family draft is retained at a time; variants are edited within it.

The explorer groups saved templates under **My library** and **In this project**. Search by name and double-click a variant to open it. Right-click a variant to open or duplicate it, or delete its library family after confirmation. Deletion removes all library revisions of that family. Projects retain their bundled revisions.

The editor supports paper presets/orientation/margins, structured tables, single/range cell selection, split/merge, per-row subdivisions, boundary/move/resize handles and row/column insertion. Text/captions share base font/alignment attributes; literal/variable editing is shared with free template text. Lines/rectangles/paths, appearance controls and portable PNG/JPEG/SVG artwork/cell pictures are available. Cells choose text or picture; legacy mixed cells are retained until explicitly resolved. Table Layout changes structure; numeric Resize remains separately available.

Save publishes a complete immutable revision to `drawing-templates.json` in native application configuration storage. It does not assign or update project sheets. Explicit project import bundles the exact revision and is undoable; Add sheet can import directly. New-sheet creation, existing-sheet settings and Project properties defaults share saved library/project choices with exact revision/source, paper orientation and expandable layout previews. Reading choices never opens an authoring draft or imports content. Library-only bodies import atomically with Apply; cancellation and Preview retain history. Unavailable/conflicting libraries show a warning while bundled choices remain usable. Duplicate opens a clean family as an unsaved independent copy; rename it in the inspector before saving. Save as new publishes current content under a fresh definition, switches only after success and preserves exact undo/redo history. Both leave existing sheet pins intact. The explorer shows expandable exact publication identity and distinguishes same-name saved choices. Edit → Review template revision (also Drawing → More… and command search) lists exact project pins and owner documents. Choose a saved revision and sheets, resolve missing variants explicitly, then preview current/proposed live layouts and drawing-list coverage before Apply. Changed inherited sheets become explicit pins; unselected sheets and defaults stay pinned. Undo restores exact inheritance and imported bodies. Select document defaults to include every inheritor while retaining inheritance. Explicit overrides remain pinned unless checked. Template paper properties author stable text/integer/boolean Sheet fields; shared variable pickers bind them. Sheets and paper edits explicit values over template defaults and shows missing required/retained entries. Revision review maps source identities, literals or target defaults; required/typed values validate before Apply. Unmatched values survive adoption and undo. See [ADR 0091](decisions/0091-document-defaults-and-sheet-entry-values.md). Sheet paper/margins resolve from saved variants; source placement stays editable. Existing project bodies reopen offline.

Reusable title blocks, richer field types/cross-definition mapping, general content-region/anchor authoring and explicit sample-data preview remain future work. Paper presets do not establish standards-compliant borders. See the [template contract](template-editor-plan.md).

## Symbol library and editor

Library → **Symbols** opens/focuses one modeless detached library window. Browser hosts use an in-app fallback. Search filters the category→definition tree and the shared list/thumbnail results, with one result per definition. Choose an exact body in the inspector’s **Symbol revision** selector; historical matches remain searchable. Inspect exact revisions, manage categories/metadata, duplicate, recommend, or choose Edit/Place. Edit symbol keeps the definition and pin identities. Saving a built-in edit puts the revised definition in My library. Delete symbol asks for confirmation and permanently deletes all catalogue revisions of the definition. Projects keep their bundled bodies. Older catalogues expose their previously removed entries for explicit deletion or restoration.

Edit opens/activates a draft in the **main workspace**. Several symbol drafts retain independent selection, camera and history. New starts blank; unfinished drafts have navigable publication diagnostics. Use shared artwork/pin tools to select, move, reshape, duplicate, arrange or delete existing content. Save revision, Save as new symbol and Discard have separate meanings.

Pins have stable identities, variable counts, facing/leads and circle/square/triangle/pill markers. Move identifier text by dragging it or editing relative X/Y offsets. Shared grid snapping applies; marker/label edits do not move electrical terminals. Definition labels are local; placed labels resolve real terminal numbers.

Drawing → Symbol places new equipment; Existing places a representation of selected existing equipment. Right-click a placed symbol body → Edit symbol opens its exact referenced body. Library browsing alone never changes the active editor or places content.

Drawing → **More… → Review symbol revision** reviews selected same-definition occurrences on the active sheet. Compare artwork/pins, map surviving/new pin identities to real terminals and review route effects before Apply. Count mismatches are blocked. Adoption is one exact project transaction; other occurrences remain pinned and projects reopen without the library. Project-wide usage/adoption, multipart/subset mappings and terminal topology edits remain extensions.

## Local verification

Install the locked browser runtime once:

```sh
cd apps/desktop
npm exec -- playwright install chromium
```

During UI development use `cargo xtask ui-workflow "test name fragment"` for the current edit and `cargo xtask ui-smoke` for the slice. At batch integration run `cargo xtask full`, `cargo xtask ui` and `cargo xtask desktop`. Their exact coverage and last recorded results are in the [testing strategy](testing-strategy.md#local-check-profiles) and [checklist](implementation-checklist.md#recorded-verification).

Browser workflows run the Rust harness on loopback 3838 and Vite on 1421 with temporary approved files; they do not mock the model or contact remote services. Both ports must be available and local loopback binding permitted; a restrictive execution sandbox can deny binding even with cached dependencies. The [testing strategy](testing-strategy.md#local-check-profiles) describes the bounded cold-host startup allowance. The harness accepts bounded requests from known local origins and is not a production HTTP service or arbitrary-file API. Native desktop uses IPC. Screenshots/probes go to ignored `target/ui/`.

For the actual native library smoke, build the debug app above, then run `npm run test:native-library` from `apps/desktop`. This exercises the real Tauri/WKWebView through DOM automation. It does not establish physical pointer/IME/accessibility, complete native chooser behavior or Windows/Linux acceptance. The desktop gate separately checks native file-drop interception is disabled so internal HTML sheet/tab drops can reach the frontend; that configuration check is not an OS drag test.

## Prototype boundaries

Scene projection is currently complete rather than virtualized. No large-document/native-latency, font/PDF parity, release packaging or cross-platform runtime guarantee is asserted. UI camera, selection, preferences and preview tokens are outside project files. Unsaved drafts/history have no crash recovery. Broader recovery, hierarchy/parts/pinouts/Git and production output remain in the [roadmap](roadmap.md).

Project diagnostics groups both-free conductors into one spare/unfinished row, keeps both A/B ends in its counts, identifies empty cable groups and shows actual cable membership. Review wire endpoints opens the captured conductor; a single free end is preferred. Review cable opens the exact current grouping, including empty groups and unplaced cores. These links validate the original report revision and require Refresh after edits, equal-content undo/redo or project reopening. See [ADR 0096](decisions/0096-actionable-cable-and-spare-diagnostics.md).

Select a real conductor in the Electrical explorer to edit its optional **Wire number** in Properties. Enter or Tab completes the captured edit; Escape reverts pending input. Clear the input to remove a number. Values preserve case and leading zeroes, and duplicates anywhere in the project reject without changing history. Pinned conductors permit this project parameter while keeping source-derived wiring locked. Save/reopen and undo/redo retain exact numbers. Reports → **Export wire list CSV with wire numbers** selects the extended CSV; the original export retains its headers. Continuous automatic numbering remains future work ([ADR 0098](decisions/0098-manual-project-wire-numbers.md)).

A selected real conductor also exposes **Core mark**, three ordered **Physical colour** descriptions and **Nominal area (mm²)**. Leave trailing colour inputs blank; clearing all three removes the description. Area accepts exact positive decimals with up to six fractional digits and canonicalizes display without rounding. Pinned source attributes remain read-only until Make local or explicit revision adoption. Core marks are unique within a cable, and transfer Preview rejects destination collisions without changing the project. Reports → **Export wire list CSV with physical fields** explicitly adds these values; existing formats remain available ([ADR 0099](decisions/0099-physical-conductor-fields-and-core-marks.md)).

Select real conductors in the Electrical explorer (Shift selects several), then use Edit → **Number wires…** or command search. The review retains those targets in conductor-ID order. Fill mode preserves existing numbers; **Replace existing numbers** explicitly includes them. Enter literal prefix/suffix and positive start/step with 1–20 minimum digits. The complete old/new list updates automatically; Apply commits one undo operation, waiting for the latest validation if needed. Collisions anywhere in the project reject without skipping numbers. Cancel creates no history, and later edits never renumber wires automatically. See [ADR 0100](decisions/0100-reviewed-batch-wire-numbering.md).

## Junction and splice creation

Use **Edit → Create junction or splice…** to choose Junction or Physical splice, designation, terminal number and project/subsystem scope. Choose only the free wire ends that should meet at the new real terminal. Zero ends creates an unconnected draft. Pinned wires and cable cores show why they are unavailable.

The complete creation validates automatically as fields change. If a chosen wire has drawing routes, explicitly approve removal of every listed route, including hidden views; the first workflow creates no symbol or anchors. Place an appropriate one-pin symbol and redraw separately. No crossing, route point or label establishes connectivity. Apply commits one undo step; Undo restores exact free ends and removed geometry. Cancel and invalid/stale reviews preserve history. Text/IME input remains local to the dialog.

The Electrical explorer distinguishes Junction/Splice labels. **Reports → Export device inventory CSV** captures actual device classification and terminal identities in a separate versioned format; the original wire exports remain available. Project v24/body v6/library v4 preserve classifications offline. Existing-device reclassification, automatic junction placement, mid-wire splices and cable construction artwork remain extensions. See [ADR 0103](decisions/0103-reviewed-junction-and-splice-creation.md).


Use **Edit → Terminal bridges…** to create, replace or remove an installed bridge among at least two real terminals in one immediate scope. Choose the installed bridge and scope, check membership, then Apply; the membership comparison updates automatically. Remove bridge executes directly. Source-owned bridges are read-only until Make local or adoption; private pinned terminals are unavailable. Editing membership automatically invalidates and replaces its comparison. Cancel preserves history; each applied change is one exact undo. This adds continuity without changing wire ends or drawing geometry. **Reports → Export terminal bridges CSV** saves explicit member identities through the revision-checked chooser/download flow. Project v25/body v7/library v5 retain bridges offline. Bridge artwork and interface-crossing placement remain future work. See [ADR 0104](decisions/0104-installed-terminal-bridges.md).

Use **Edit → Cables and cores… → Pairs, screens and bonds** on an existing cable to add/remove unordered pairs, explicit screen coverage and screen-port bonds. A screen's A/B port follows the corresponding cable overview end; terminal choices use real endpoint ownership/exposure. The exact before/after construction comparison updates automatically; **Apply cable changes** waits for its latest validation and commits one undo operation. Grouping and construction drafts are separate until Apply/Cancel; create/apply a new cable first. Invalid references remain visible and require explicit resolution. Removing a screen retains its bonds until you explicitly remove them; grouping removal requires clearing construction first. Source-owned cable bodies require Make local or adoption. **Reports → Export cable structure CSV** includes pairs, coverage, both screen ports and bonds with revision checks. No wires, end attachments or drawing geometry are created/rewritten by structure edits. See [ADR 0105](decisions/0105-cable-pairs-screens-and-bonds.md).

Use **Edit → Hierarchy overview and detail…** to create a local subsystem, move a local device to a functional scope, expose/remove an existing terminal interface, or configure a schematic sheet's hierarchy layout. Configure a detail sheet's functional scope first. On its parent overview, add immediate device/subsystem placements with exact X/Y micrometres, select existing cable overviews and explicit detail destinations, or place same-terminal interface continuations. Preview shows exact before/after positions and links; Apply is one coherent undo operation. Resolve incoming links before changing a destination focus, and remove representations before deleting their physical targets. Invalid previews retain field values; edited previews and IME input cannot apply stale proposals.

Click a linked subsystem block or continuation marker to follow its exact destination. **Edit → Return from hierarchy detail** returns along the transient trail with the existing per-sheet camera/selection behavior. Click a cable overview to inspect its actual core A/B assignments and pair/screen/bond counts, choose an explicit real core placement, or open the existing cable/construction or endpoint review. No wire/core is invented by an overview. Numeric hierarchy placements are separate from generic drawing move/style tools and real terminal anchors; pointer placement/bend handles remain extensions. Layouts/links persist in project v27; the return trail is session-local. See [ADR 0106](decisions/0106-hierarchy-overview-detail-integration.md).

## Live connection labels and profiles

**Edit → Connection labels and profiles…** opens captured authoring for real connector devices, immutable local profiles/copies, explicit contact-to-terminal maps and sheet-owned live labels. Start with a generic seven-contact arrangement or create/edit numeric contact geometry and explicit alternate faces. Create a real device separately when needed; placing a label does not create terminals or wires. After applying a new profile/device, reopen the review to use it.

Choose a device/profile and map each contact explicitly, or leave it unmapped. Choose face, table or combined composition, exact origin, quarter-turn rotation and face scale. Shared font, colour, named-style and dimension controls edit drawing appearance; Default resets an override. Changing device/profile clears draft maps. Click, keyboard-activate or right-click a canvas label to edit its whole representation. Real wire/terminal edits use the existing electrical inspector and termination review and update live label rows automatically.

**Import Pinout Generator document v1** accepts pasted JSON with explicit schematic µm per source unit. Preview displays converted geometry, all diagnostics and unapplied assignment/colour/presentation data. Apply imports only the profile geometry. Source files and electrical assignments remain intact. Undo restores exact project intent; reload recovers the last submitted preview draft and requires a fresh preview before Apply.

Tables wrap and expand to keep every contact and attached ordered end visible. A label beyond the sheet or overlapping title-block/template fields gets a warning; resolve it by moving it, adjusting text size or using another sheet. The fitted preview shows the complete composition. This is not print/PDF pagination. Shared profile publication, custom label templates, file chooser import and generic pointer/bulk-inspector integration remain extensions. See [ADR 0108](decisions/0108-desktop-connection-label-authoring.md).

## Manufacturer part mapping

Edit → Manufacturer part mapping… opens a captured real-device review. Create an immutable local device/connector declaration or choose an existing bundled revision, enter independent requirements, and explicitly map every physical contact to a real terminal or Spare. Preview shows before/after selection and compatibility findings; accepted unknowns remain Unverified. Existing sources are read-only, and pinned devices require Make local before changes. Unassigning retains requirements. Current device BOM observations include unassigned devices; desktop BOM file export remains an extension. Cable parts and bundled subsystem adoption have their own reviews below.

Drafts survive webview reload within the running host, including unfinished exact numeric text, and revalidate automatically. Other project edits and native lifecycle/chooser operations protect the retained review. Composition retains text input and suppresses action shortcuts; Ctrl/Cmd+Enter applies outside composition, waiting for current validation. See the [part contract](manufacturer-parts.md) for scope and [ADR 0110](decisions/0110-captured-manufacturer-part-mapping.md).

## Cable part mapping

Edit → Cable part mapping… captures actual cables/cores and offline part revisions. Create an immutable local source or choose a saved body, enter independent real-core role/voltage/current requirements, and explicitly map every source core to an actual conductor, including spare cores. Actual area/ends/construction are read-only; declared source area, pairs and screen layers are separate. Preview exposes all modeled mismatches/unknowns; acknowledgement keeps unknowns Unverified. Unassign preserves requirements, while Clear part selection and requirements permits later regrouping. Existing sources are read-only, and pinned cables require Make local.

Exact unfinished fields survive webview reload within the running host and revalidate automatically. Native lifecycle/chooser guards protect the retained review; text stays enabled during composition while structural/action controls are suppressed. User changes enter one normal command batch with exact undo and offline v30 storage. See the [cable review contract](manufacturer-parts.md#desktop-cable-part-review). Reusable instantiation/adoption is available headlessly, with captured desktop review for bundled revisions below; catalogue distribution, purchasing lengths and desktop BOM file export remain extensions.

## Subsystem revision review

Edit → **Review subsystem revision…** (also command search/remappable action) compares one real pinned occurrence with an explicitly chosen bundled revision from its lineage. Review source electrical/part changes, real maps, compatibility and wire-number effects before Apply. Local variants remain read-only. Interface conflicts show their source differences and block Apply until resolved outside the review. Exact undo/save/reopen and retained submitted choices through live webview reload are supported. No catalogue import/publication/placement, automatic latest revision, local merge or multi-occurrence desktop adoption is supplied. See the [adoption contract](manufacturer-parts.md#desktop-subsystem-adoption).

## Drawing Arrange pins

Use the chevron at the right of the ribbon tabs or **View → Toggle command ribbon** to switch between full commands and tabs only. Selecting a tab opens its commands. With keyboard focus on a tab, use the arrows to browse and Enter to expand. This layout preference follows the desktop across editors and reloads. **Preferences → Layout** previews the setting, and **Reset workspace layout** restores the expanded ribbon.

Drawing → **Arrange ▾** opens the complete Move/Rotate/Mirror/Align/Distribute list. Pin/unpin controls work independently of the selected objects and keep the dropdown open. Arrow buttons order pins; Reset Arrange pins restores Move, Rotate and Mirror. The group keeps its existing width, showing up to four pins; further saved pins remain in the dropdown. View → **Customize drawing ribbon…** and command search open the same controls.

**Electrical** groups working device placement, wiring/endpoints, junctions/bridges, cables/cores, hierarchy and device/cable part mapping. Devices ▾ also contains connection labels; Wiring ▾ contains routing, path editing and numbering. **Review** groups diagnostics/connections, six existing CSV formats and explicit symbol/template/bundled-subsystem revision reviews. Each group supports saved pins, ordering and independent reset through its footer dropdown. Cables opens the existing core/spare/construction review. Device inventory CSV remains distinct from future manufacturer BOM export. The last sheet ribbon choice returns after visiting a template or symbol editor. See [ADR 0116](decisions/0116-electrical-and-review-ribbons.md).

Pins are local workspace preferences, outside project history and file storage. Reload restores them. Unknown saved references are retained with a notice; malformed/future saved settings stay unchanged until explicit reset. Storage failures keep session choices and explain that they could not be saved. Opening a command menu or changing pins preserves pending fields; an actual command keeps its normal validation/completion policy. See [ADR 0115](decisions/0115-drawing-arrange-ribbon-pins.md).

View → **Drafting layout** opens the explorer and collapses Properties; **Inspecting layout** opens both panes. Both are available through command search. Header/rail toggles and explicit Properties navigation also remember their resulting pane choice across reloads, shared by drawing/template/symbol editors. Selection alone does not change the layout. View → **Reset workspace layout** restores Inspecting and replaces invalid saved preferences. The View menu reports retained unsupported preferences or session-only storage failures. Sheet field drafts survive layout changes; pending definition fields and composition retain their guards. See [ADR 0117](decisions/0117-remembered-workspace-layouts.md).

Library shows Symbols, Cables, Drawing templates and Manufacturer parts. Manufacturer parts opens a reusable cross-project device/connector catalogue with searchable revisions, new declarations, duplication, immutable publication, remove/restore and explicit Add part to project. Project terminal mapping stays in Electrical → Parts. See the [manufacturer library contract](manufacturer-parts.md#reusable-manufacturer-library).

Command search accepts names, action IDs, descriptions, registry keywords and ribbon/menu locations. Multiple words may match across those fields; exact names/IDs rank first. Each result shows its description, shortcut, location and unavailable reason. Down/Up browse available results; Enter runs the first result only when available. Escape dismisses search, and typing/composition keeps normal input ownership. Filtering preserves the original captured targets and revision. See [ADR 0118](decisions/0118-command-discovery.md).

The duplicate File ribbon has been removed. Use the **File menu** for New/Open/Save, project properties, new sheets and company/contact profiles; Quick access retains Open/Save/Undo/Redo. **Search commands** is visible at the right of the application header with its effective shortcut, replacing the permanent scroll instructions. Drawing defaults/sheets remain in Drawing More/Edit; cables and reports remain in Electrical/Review. See [ADR 0119](decisions/0119-file-menu-and-search-access.md).

**File → Preferences → Object defaults…** edits the user baseline for new projects. The header cog opens the same Preferences window. Apply writes the baseline immediately. File → New copies it into the new drawing before the first undo step. Save the project to carry that copy to another computer. Edit → Drawing defaults… adjusts the current project.

**File → Preferences → Appearance → Drawing sheet** offers white paper, beige sepia paper with gently muted ink, and charcoal paper with reversed ink brightness. This choice also applies to on-screen template and sheet previews.

File → **Preferences…** (also in command search) previews System/Light/Dark and Compact/Comfortable through visible radio rows. Cancel/Escape restores the applied appearance; Apply saves and keeps the dialog open; OK applies and closes. Appearance is now one page in the searchable Preferences window. Layout previews Drafting/Inspecting/custom pane visibility through the shared shell; Measurement units stages mm/in/µm until Apply and rejects invalid unfinished lengths before other owners advance. Reset affects only the selected page and is staged until Apply/OK. Preferences stay outside project history and drawing colours. Invalid saved data is retained until explicit reset/apply; failed writes keep session choices and explain the failure. Other windows receive committed appearance through storage events without replacing an open local preview. The existing grid dialog uses the same compact styling and native **Dots / Lines** choice row, with its exact spacing/validation and independent visibility/snapping checkboxes. See [ADR 0120](decisions/0120-appearance-foundations-and-segmented-choices.md).

The first compact-workbench presentation rollout uses distinct drawing primitive/picture icons, 20 px ribbon glyphs and readable 11 px captions while retaining the 96 px ribbon and saved pin positions. Electrical and page explorers use semantic SVG icons, consistent hierarchy alignment and 28/32 px Compact/Comfortable rows. Imported long names retain ellipsis and full hover titles; object selection and sheet navigation retain separate identities. Template and symbol definition trees now share compact icon/label rows and visible selection. Full literal names remain available in titles. Catalogue categories, definitions and revisions use the same row-height tokens; deep paths scroll inside the sidebar and revision rows reserve readable recommendation text.

Shared pane headers retain their 35 px track with readable titles and SVG collapse controls. Main menus and project/symbol context menus show semantic icons and effective shortcuts. Main menus scroll within small windows: Down/Up browse enabled entries, Home/End reach their ends, Left/Right switch menus, and Escape closes and returns focus. Outside pointer/focus departure also dismisses menus. These local navigation keys preserve pending text and document history; native buttons and the existing action dispatcher run commands. See [ADR 0123](decisions/0123-shared-headers-and-bounded-menus.md).

Preferences categories support Up/Down and Home/End; Primary+F focuses search and Enter reveals a matching field. Escape clears a nonempty search before cancelling. Apply advances changed owners only; Cancel restores the latest applied appearance/layout, including newer cross-window commits. Existing immediate pane and unit controls retain their behavior. Units reload from the saved key; live unit changes across already-open windows remain separate from appearance/layout synchronization. See [ADR 0124](decisions/0124-navigable-workspace-preferences.md).

Open/Save as now show waiting/cancelled status, and native project/CSV pickers are parented to the workspace window. Main menus retain pointer targets through an empty native focus transition; outside focus arrival, outside pointer presses and Escape still dismiss them. Restart the desktop host after rebuilding native changes.

Ten engineering review dialogs now share a compact header, scrollable evidence area, visible validation band and fixed Cancel/Preview/Apply footer. Mapping/comparison dialogs keep extra width for complete evidence; unchanged proposal/approval guards still control Apply. Project properties, company/contact profiles, drawing defaults and sheets/paper now use the same framing while retaining native form ownership, exact units and their existing draft/review guards. Profile library and sheet management actions sit beside their selectors; preview/apply/close stay in the footer. Symbol placement, Save as new symbol and symbol/template revision adoption also share the frame, including complete comparison/mapping evidence and native Enter-to-pointer placement. Preview captions retain readable paper ink in dark mode. Remaining specialised catalogue and creation dialogs are separate migrations. See [ADR 0127](decisions/0127-symbol-and-template-review-presentation.md). See [ADR 0125](decisions/0125-native-menu-reliability-and-review-dialogs.md) and [ADR 0126](decisions/0126-shared-form-dialog-presentation.md).

After an embedded debug build, `npm run test:native-dialog` runs the isolated Tauri/WKWebView lifecycle smoke with temporary project/configuration files and scripted chooser outcomes. It exercises repeated cancellation, failure, successful open and Preferences activation. It does not operate the actual Finder panel; normal app sessions and release builds always use the OS chooser.

The ribbon, project browser and inspector now use floating-style inset cards with rounded corners, themed shadows and shared gaps. Sheet, template and symbol editors retain the same shell and collapse controls. These are anchored surfaces; freely movable panels remain future work. See [ADR 0128](decisions/0128-floating-workbench-surfaces.md).


## Interface palettes

File → Preferences → Appearance offers Verdant, Harbour, Kiln, Cobalt, Tangerine, Teal and Tomato palettes, each
with Light/Dark/System mode and independent density. Cobalt, Tangerine, Teal and Tomato pair saturated highlights with neutral grey
panels and structural surfaces. Selected controls use the paired selection ink;
in dark mode this is dark text and icons against the vivid fill. Palette changes preview
live; Apply keeps the dialog open, OK applies/closes, and Cancel restores the
latest applied choice. Reset appearance remains staged until applied. Sheet,
template and symbol pills use distinct blue, violet and amber identification
cues. Document ink and paper keep their authored colours. See the
[theme guide](interface-themes.md) for extension and compatibility details.


## Canvas workspace and tool panels

The canvas extends behind the ribbon, side panels and bottom editor pills.
Collapse a pane to reveal more drawing space; Fit places the sheet or definition
inside the currently unobscured area. Exposed gaps now belong to the canvas.

Drawing → Text opens a floating **Place text** panel with focused multiline
content, X/Y and Apply/Cancel. Enter adds a line; Ctrl/Cmd+Enter applies. The
panel is non-modal, so pointer placement remains available outside it. Existing
move/arrange/path/wire controls use the same floating presentation. The idle
movement strip is gone. Template inline text remains close to its chosen anchor
and is bounded between the overlays. Panels remain anchored; free dragging and
detached tool windows are not implemented. See
[ADR 0130](decisions/0130-full-canvas-and-floating-tool-panels.md).


## Electrical explorer actions

In Electrical explorer, right-click an object or focus it and press Shift+F10
(or the Context Menu key). The popup selects that object alone and offers its
applicable existing actions: Properties; device part mapping/connection labels;
cable cores/parts; conductor endpoints/numbering; route or symbol editing.
Unavailable entries retain their tooltip reasons. Up/Down and Home/End navigate;
Escape dismisses and returns focus to the row. Existing captured reviews retain
all preview/apply/undo rules. Finish or revert unfinished property fields before
opening the popup. Canvas equivalents and mixed-selection menus remain later
work in the [workflow tasklist](ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21).


## Linked object navigation

Right-click a sheet drawing object for its applicable registered actions,
including drawing Move/Rotate/Mirror, project Delete, Remove from drawing and electrical reviews where
supported. A symbol's Remove representation preserves the real equipment.
Shift+F10 or the Context Menu key opens the same menu for one selected canvas
object. Escape returns to the originating canvas or explorer row.

**Find in explorer** opens Electrical mode, reveals the exact object through
collapsed ancestors and focuses its row without panning the drawing. **Locate
on drawing** opens and centres an exact drawing representation on its attached
sheet. Both commands are also in View and command search. Locate uses a captured
matching sheet or a unique attached sheet for exact drawing targets. Otherwise,
it offers a sheet choice. Devices, terminals, conductors and cables open a compact
list of their actual attached appearances, labelled by sheet, view and object type.
Full identities are in tooltips and accessible names. Arrow keys browse; activation
opens and centres the chosen representation. Current-view rows preview without
panning; other-view rows wait for a choice. Escape/Cancel preserves the source
selection and camera and returns focus to its explorer row. Changed sources,
revisions and pending edits cannot silently retarget the choice. Objects without
an attached representation explain why Locate is unavailable. Mixed-selection
context actions remain later work. See [ADR 0134](decisions/0134-physical-object-drawing-destinations.md).


Hover an electrical explorer object to highlight its actual representations in
this drawing view, or hover a representation to highlight its related source
rows. This temporary emphasis leaves selection and the camera alone and clears
when leaving, moving the camera or starting another interaction.

For overlapping objects, right-click the overlap and choose **Select other…**.
For keyboard use, select one visible drawing object and focus the canvas for
Shift+F10 / Context Menu, or use View/command search. View/search prefer that selected object; without
one they use a fresh canvas pointer location. The compact list shows names and
kinds; hover or focus a row to preview that exact object. Arrow keys navigate,
activation selects one object and Escape/Cancel keeps the current selection.
Full IDs are available through tooltips and accessible names.

Keyboard picking finds a verified visible sample on the selected object's actual
rendering, preferring a point with more overlaps. It does not pan or claim to find
every crossing along a large path. Bring an offscreen/covered object into view,
or use the pointer for another specific part. Old cursor locations expire when
the document, sheet, view, camera or canvas viewport changes. Changing the selected
keyboard anchor invalidates the picker too. Pending fields and active tools must
be finished first. See [ADR 0135](decisions/0135-keyboard-overlap-starting-points.md).


In Select other, **Add to selection (N)** keeps the group captured before the
object menu opened and adds the chosen candidate. Shift-click or Shift+Enter
also adds. Choosing an already selected object keeps it selected; ordinary
activation replaces the selection. The picker validates the captured context
against the core before accepting it and leaves unfinished fields alone.

Right-click a selected member to keep a group selected. Canvas group menus offer
whole-group Properties, applicable layout operations and drawing-only deletion;
electrical explorer groups offer Properties. Unsupported commands explain why,
and single-object electrical reviews are omitted for groups. Shift+F10 / Context
Menu on the canvas also opens group actions. For group overlap picking, point at
the intended overlap first; no member is guessed as the keyboard anchor. Clicking
outside the group retains ordinary single-object menu preselection. Add in the
picker restores the original group plus your choice; Cancel keeps that menu
preselection. See [ADR 0136](decisions/0136-additive-picking-and-selection-menus.md).


Text and symbol placement panels now show the content/position stage, next-step
instructions and preview errors beside the retained fields. Apply and Cancel stay
in a footer outside the scrolling content, so enlarging the text field does not
hide the actions. Exact position can be collapsed; it starts expanded and keeps
the current tool owner's disclosure state. Apply explains whether validation or
placement is still in progress. Preview errors retain input, and the stage does
not repeat on every pointer movement. Existing newline, Ctrl/Cmd+Enter, numeric
Enter, Escape, snapping and closed-token behavior remain. Later guidance
slices are described below. See [ADR 0137](decisions/0137-text-and-symbol-tool-guidance.md).


Path drawing now shows accepted-point stages and keeps Add, Back, Finish and Cancel
outside the scrolling controls. Exact position can be collapsed with native
Enter/Space; Tab moves through its controls and Escape still cancels the tool.
Coordinate Enter adds a vertex, canvas Enter finishes the accepted path and
Backspace removes the last accepted point. Invalid preview input stays in place
with a local error until corrected or cancelled.

Line and rectangle drawing now show a start/finish panel with Cancel. Click the
start and finish points, or drag and release, as before; there is no extra Finish
confirmation. A cancelled/replaced shape cannot receive an old queued endpoint
or be cleared by its predecessor's delayed reply. Movement/layout guidance is
delivered below, followed by wire/route guidance. See [ADR 0138](decisions/0138-path-and-shape-tool-guidance.md).


Move, Rotate, Mirror, Align origins and Distribute origins now use the same shared
on-canvas guidance and fixed Apply/Cancel footer. Move shows reference and exact
absolute destination; rotation/mirror keep an explicit pivot. Alignment exposes
one exact coordinate and distribution explains its retained outermost origins
without showing irrelevant coordinates. An unchanged layout offers Apply to close
without a document edit. Preview errors stay in the panel and retain exact input;
composition/repeated Enter/Escape are protected. Exact coordinate disclosures start
expanded and remain native controls. Ordinary drags hide these controls; explicit Move precisely/M retains them. Drag release still drains the final movement
preview, with the existing closed-token commit and exact undo. Wire/route guidance
is delivered below; panel repositioning remains later work. See
[ADR 0139](decisions/0139-movement-and-layout-tool-guidance.md).


Wire uses a compact on-canvas toolbar for direct floating drafting, with explicit existing/new
connection choice when real pins already have matching conductors. Flip bend, Back, Finish and Cancel
stay outside the scrolling body. W first asks for a real conductor and selects its
existing route without an edit when present. Missing choice explains the disabled
Finish rather than creating another conductor automatically. Unambiguous valid
pin clicks still finish as before; no extra confirmation is introduced.

Edit wire path now has local errors, a fixed Collapse section/Apply/Cancel footer and native Exact
geometry disclosure. Segment fields show their perpendicular X or Y coordinate;
interior vertices show both X/Y while attached pins stay fixed. Numeric composition
and repeated keys are protected. Choosing a different segment/vertex waits for its
acknowledgement before Apply becomes available. Valid previews clear corrected
status-bar errors without repeating messages for every pointer update. Dragging hides the numeric panel and retains final
preview draining and exact undo. Cancellation/replacement cannot receive old error,
initialization or commit callbacks. Panel repositioning and physical native
interaction remain separate. See
[ADR 0140](decisions/0140-wire-and-route-tool-guidance.md).


Command search now includes **Commands / Design objects** modes. Design objects
searches the current project's devices/designations, exact wire numbers, cables
and sheets, grouped with hierarchy/document context and stable identities. Physical
results **Reveal in Electrical explorer** without changing selection/camera; select
or use the focused row's existing context menu for inspection/drawing navigation.
Sheet results open their exact captured destination, including previously closed
sheets. Browsing and cancelling never edit the project. Pending fields and changed
project/context disable navigation with an explanation; return to a drawing sheet
before navigating from a definition editor. More than 100 matches asks for a refined
query. Exact IDs remain in tooltips/accessibility labels.

Commands remains the default on reopening. An empty command query promotes up to
eight **Recently chosen · this session** commands with their current availability
and shortcuts. These IDs are transient presentation rather than saved project data
or successful-edit history. See
[ADR 0141](decisions/0141-current-project-design-search.md).

Physical connection tracing (UI4.1a) is available in Reports, command search,
Review → Inspect's dropdown and single-terminal/wire/anchor/route context menus.
The shared report panel follows actual attachments, lists every attached sheet
appearance and permits inspection of unplaced members. It excludes bridges,
internal links and screen bonds. **Reports → Trace continuity** follows those
declared relations in a separate mode, showing physical objects and explicit
relationship participants independently. Screen coverage does not join cores.
Edits invalidate links. Refresh trace retains the original physical seed;
unfinished properties must be finished or reverted before navigation.
See [ADR 0142](decisions/0142-physical-connection-tracing.md).

Continuity tracing also appears in Review Inspect, command search and single
wire/terminal context menus. Relationship links inspect actual terminals/cables
and locate terminal anchors; no relation artwork is inferred. Refresh retains the
original seed and physical/continuity mode. See
[ADR 0143](decisions/0143-declared-continuity-tracing.md).

Schematic text/symbol placement provides **Place another** in the floating tool;
the symbol chooser also supports it for exact placement. It places the current
preview then prepares a fresh one. Apply remains one-shot, and Escape drops only
the next preview. Connection labels provide the same choice for new labels only,
retaining explicit equipment/profile/maps and requiring another Preview. See
[ADR 0144](decisions/0144-explicit-repeated-sheet-placement.md).

The bottom editor strip now provides **Back through hierarchy** and a compact
trail of actual visited sheets after following detail, continuation or core links.
Choose an earlier breadcrumb to return through those visits. Closed sheet tabs
reopen explicitly. This is a session history, not inferred subsystem parentage;
manual sheet switching does not invent a return path.

**Views** beside the editor pills, **View → Named views…**, or command search opens
personal saved cameras. Name and save the current camera, restore a saved view,
rename it or delete it. Sheets, template variants and symbol definitions each have
their own views. Views persist on this device for the same project/file; Save as
uses a separate scope and untitled projects keep session scopes. Changing paper,
view mapping or scale retains incompatible entries as **layout changed** until
the original layout returns or the entry is explicitly replaced. Pending fields,
tools and composition protect navigation. Unsupported preferences are preserved
until explicit reset. No camera operation edits the document or its history. See
[ADR 0145](decisions/0145-visited-hierarchy-trails-and-named-camera-views.md).

Inspector fields now label **Drawing representation**, **Electrical object** or
**Electrical occurrence parameter** scope. A selected reusable subsystem root
shows its pinned source or historical local ancestry; a symbol representation
shows its immutable symbol revision and real device identity. Pinned restrictions
identify the owning occurrence and exact source. Definition editors explain draft
scope, and Drawing defaults distinguishes inherited existing appearance from
creation presets for new objects.

Select one pinned subsystem root in Electrical explorer, then use **Make local** in its inspector, context menu, Edit menu or command search. The command unlocks only that captured occurrence immediately, retaining historical ancestry and all equipment, terminal, wiring and drawing identities. **Forget ancestry** separately removes provenance while retaining the bundled source. Both edits support exact Undo without another confirmation. Pending fields, stale revisions and invalid selections still reject. Neither publishes nor adopts a source revision. See ADRs 0146 and [0153](decisions/0153-direct-undoable-edits-and-explicit-precision.md).

**Reports → Device bill of materials / Cable bill of materials**, command search
and the Review ribbon now open actual-occurrence BOMs. Expand **Quantities by exact
part revision** for manufacturer/order-code quantities. Occurrence rows retain
generic unassigned equipment, declared-data status and expandable mapping/findings;
cable rows retain empty assemblies and free-ended cores. Counts exclude drawing
copies and unused reusable bodies. Cable quantities mean assemblies, not lengths.

**Inspect** targets the captured real occurrence. Pending fields disable report
navigation/exports; edits mark the report stale until **Refresh BOM**. Explicit
device BOM, cable BOM and cable core mapping CSV actions use the existing guarded
native chooser or browser download flow. Current-value exports reject changed or
reopened reports, replaced clients and reused tokens. The older device-inventory
CSV remains separate. No BOM action edits the project or part selection. See
[ADR 0147](decisions/0147-actual-occurrence-bom-views-and-current-exports.md).

## Floating wire drafting

Drawing → **Wire** starts directly on the canvas with a compact toolbar. Click an empty position or a real terminal, click bends, then **Enter** or double-click to finish at a floating end. Clicking a real pin finishes its explicit connection. Both ends may be floating while laying out a design. **Backspace** removes accepted bends; **Escape** cancels the draft.

Hover over a free endpoint and drag its grip to resume that same wire. Release places the first new bend; keep routing with ordinary clicks without holding the button. Finish or cancel with the same keys. Identity, physical values, cable membership, numbering and the original path are preserved; undo restores the exact prior wire. For a conductor represented in several views, attaching its free electrical end still uses **Review wire endpoints** so all views are resolved explicitly. Floating ends remain unresolved until connected or a future explicit no-connect directive is added. See [ADR 0151](decisions/0151-floating-wire-drafting-and-continuation.md).

## Joining wires

While drawing or continuing a wire, hover another floating end for a cyan merge target, or a wire section for a violet T-junction target. Available targets pulse; green still identifies real pins. Click the highlighted target to connect directly after validation. Undo reverses the entire connection; Escape cancels an unfinished route. Hover never connects. Two floating ends become one wire without a dot. A T branch creates one real junction dot; later connections reuse it.

Red targets explain conflicts. Compatible end joins retain an allocated cable core and its mappings. Mid-span allocated-core taps need a cable/splice assembly policy; merging two allocated cores, conflicting wire numbers/physical fields, pinned changes and unreviewed other views are blocked. Whole-operation undo restores the exact prior wires and geometry. See ADR 0152.


### Direct edits and explicit precision

Object and wire-segment dragging no longer opens a transient coordinate panel. Release commits the latest valid preview; invalid release or Escape cancels. Right-click an object/selected group → **Move precisely…** opens the retained coordinate tool explicitly; M and existing Move commands also remain available. Delete on a selected wire section applies its validated cut directly. Table layout Apply includes surplus-cell removal without a checkbox. Ownership edits and clicked wire joins likewise need no additional confirmation. Exact undo, model validation and stale-context protection remain. Consequences are reported after successful edits. See [ADR 0153](decisions/0153-direct-undoable-edits-and-explicit-precision.md) for the remaining input forms and automatic-preview candidates.


### Automatic comparison and one Apply

Numbering, junction/splice creation, terminal bridges, cable grouping/spares/construction, device/cable part mapping, subsystem adoption and template adoption now compare automatically as fields change. There is no separate Preview button. Apply may be clicked during validation: fields lock, the current proposal drains, and only a valid latest token commits. Errors retain the form and raw input. Ctrl/Cmd+Enter in part/subsystem forms applies directly. Necessary mappings, transfer/route choices and acceptance of unverified declarations remain explicit. Valid retained drafts revalidate after reload; invalid drafts stay editable. Remove bridge and Collapse section execute directly as undoable commands. Symbol adoption already used automatic comparison. External publication/save/export/lifecycle choices retain their separate boundaries. See [ADR 0154](decisions/0154-automatic-form-previews-and-single-apply.md).

### Cable type library

Open **Library → Cables** or **Edit → Cable library…** to open a separate, modeless desktop window. Move it next to the drawing or onto another display to read schematic notes while entering a cable type. Its bounds are remembered independently of the symbol library. Create cable from type opens the project cable form in the drawing window. The browser harness uses the in-app catalogue. Browse categories on the left, sort the central list by name, core count, category or revision, and edit the selected cable in the right-hand inspector. Create nested user categories, tags, named custom properties, optional maker/part/datasheet descriptions and up to four embedded PNG/JPEG photos. Save publishes an immutable name/core-count body; Remove/Restore preserves history. Core count is initially 1–128. Search includes tags, category paths and custom labels/values. Revert releases unfinished input; failed/conflicting writes preserve it. The inspector’s **Cable revision** selector switches the exact saved body while results retain one entry per cable definition. Search includes historical revisions, and a selected matching revision remains visible. Native storage is application configuration `cables.json`; browser tests use an isolated local file.

**Create cable from type…** copies the selected revision's name/count into Cables and cores. Choose real overview endpoints and Apply to create a cable with actual free-ended spare conductors in one undoable edit. Library publication remains separate from project Undo. This handoff does not pin the project to the type or copy informational properties/photos into checked electrical/manufacturer fields. Use **Edit construction…** on the library type for hierarchical layers, groups and core properties. **Core cross-section** edits individual real project cores. See [cable library](cable-library.md) and [ADR 0155](decisions/0155-generic-cable-library-and-core-count-presets.md).

## Catalogue trees and compound column filters

Manufacturer parts now use a category → manufacturer → series → model → part tree, with Project declarations and Removed parts alongside Devices and Connectors. Selecting a child scopes the results to its descendants; All parts clears that scope. This replaces the separate series/category dropdowns. Counts reflect distinct matching definitions, and revision selection remains in the inspector.

Symbol, cable and manufacturer column filters combine with one another, global search and tree scope. Click a header and type a predicate; use the small × in that header or its labelled chip above the results to remove just that filter. Escape clears the currently edited predicate. Other filters survive sorting/reordering. Active chips remain visible and removable when switching to thumbnail view, and their predicates still apply. These are case-insensitive text filters and transient workspace state, not saved catalogue/project changes.


## Detached manufacturer library

**Library → Manufacturer parts** and **Edit → Manufacturer parts library…** open/focus one modeless native window, alongside the symbol and cable windows. Its independent bounds are restored on the available display. The drawing remains visible and interactive. Browser hosts keep the in-app fallback. The window reuses the same tree, compound filters, list/thumbnail views, revision picker and inspector. Refocusing preserves unfinished fields.

Publication remains external to project undo. **Add part to project** imports the chosen exact declaration through the shared controller, updates the drawing window and keeps the catalogue open. Native window close/quit protect unpublished fields; Publish or Revert first. Reload preserves the interrupted-edit guard. The manufacturer webview has its own authenticated role/session/input slot, with manufacturer operations, image validation and read-only default-symbol choices only.

The isolated native smoke runner supports `npm run test:native-library -- --manufacturers` after `npm run desktop:build -- --debug`. It uses temporary configuration/project files and checks separate-window creation, visible main drawing, off-screen-bounds recovery, close/quit protection, publication/import, reopen and main-window undo.


## Symbol and manufacturer mapping window

The manufacturer and symbol libraries open **Symbol ↔ Manufacturer part** in a separate modeless native window. It shares the Rust controller and offers symbol/MFP choices with Automatic mapping by default. Custom reveals compact click/keyboard/drag reference lists. Symbol-library targets are fixed; default-part selection belongs to the symbol inspector and assigned MFPs appear beneath the symbol. Pending fields remain guarded. The browser harness uses a separate dialog. Generic connector presets support 2, 3, 4 and 8 pins and may have maps to several parts.

New symbol placement uses its saved default manufacturer part automatically, with later reassignment through the existing occurrence review. A symbol may show a subset of the real device terminals. Placement and part assignment share one undo transaction; existing occurrences never follow later default changes. Catalogue-only connection data remains Unverified. `npm run test:native-library -- --mapping` exercises the dedicated native mapper role, shared source queries, close protection, save and normal main drawing availability.

## Mirroring schematic objects

Select placed symbols, artwork or standalone terminal anchors, then choose **Drawing → Arrange → Mirror** (also **Edit → Mirror selection**, command search or the selection context menu). Choose **Vertical axis** to reflect left/right or **Horizontal axis** to reflect up/down. The initial pivot is the first selected object’s exact origin; expand **Exact pivot** to edit it. Review the preview, then Apply; Escape cancels. Complete symbol pin geometry follows the reflection, text stays readable, and connected wires retain their real electrical bindings. Undo restores exact prior geometry in one step. Mirrored symbols survive save/reopen and use project format v34. Placed-symbol rotation and picture mirroring remain unavailable. See [ADR 0159](decisions/0159-schematic-symbol-mirroring.md).

For a complete wired group, enclosure-select the symbols, pins and connecting wires, then drag any selected member. Release moves the assembly in one undo operation, including mirrored symbols and every internal wire bend. Both attached wire ends must belong to the selected group.

Parallel orthogonal connections now stagger their bend channels automatically when a device moves, using the existing connector pitch. This also separates simple already-collapsed paths on the next move. The preview and committed drawing agree, Undo restores the exact prior routes, and electrical terminal bindings remain intact. If there is too little room, move the devices farther apart. Complex detours/free paths retain their existing local movement policy. See [ADR 0161](decisions/0161-parallel-wire-bend-spacing.md).

Generated parallel-wire fans retain a 5 mm straight run at each connector before turning, including the shortest wire. This keeps bends away from connection points on the symbol body border. Existing fans with a turn directly on the connector are adjusted on their next move.

Measurement units now also apply to generic inspector length captions, read-only object positions and route vertices, hierarchy layout coordinates/review summaries, connector-profile outlines and contact coordinates, legacy connector import scale, saved-template dimensions and template revision paper summaries. Captions, values, tooltips and accessible names refresh together when units change. The exact integer micrometre document/bridge contract remains unchanged; untouched rounded inch displays retain their original coordinates. Historical import provenance, saved engineering names and physical conductor area units retain their own meaning.

Alt-click orthogonal wire segments to toggle a group, then drag one selected span to nudge them together with fixed attached pins. Escape cancels the drag; a second Escape clears the group. One Undo/Redo restores/reapplies the complete edit. Edit wire path also provides shared exact X/Y offsets for the group. Whole-wire deletion and ordinary layout transforms stay disabled while segments are selected. The selection is transient and cleared after a committed geometry change. See [ADR 0163](decisions/0163-multi-wire-segment-nudging.md).


Cable connector symbols use the normal symbol library. Choose **Cable connector
(2/3/4/8 contacts)** for a single cable attachment; its real contacts can also be
shown using **Place existing device representation** and a detailed pin symbol.
For equipment ports, first place a detailed symbol mapped to its existing device
terminals, then use **Electrical → Cables → Connectors → Declare equipment port**.
Existing-device placement offers that named connector group.

**Connectors → Connect cable** defaults to matching exact contact references.
**Define on a detailed sheet** leaves actual core ends unresolved for explicit
termination with the existing wire tools. The same connectors on another sheet
reuse their cable, including custom wiring. **Unused contacts** declares intentional
external no-connects and rejects contradictory wiring. Simple connector MFP choices
use the MFP picker only; detailed contact changes require a detailed symbol.

To draw a cable directly, choose **Wire**, click a cable connector symbol, then
click another cable connector. The tool changes context at the clicked targets,
previews the cable and maps references automatically. Escape cancels. The exact
endpoint dialog is optional. Individual pins keep their normal wire behavior;
cable-to-pin fan-out remains future work (decision 0168).


Cable paths support the wire geometry controls: empty clicks while drawing add
orthogonal bends, dragging a span offsets it, and selecting a cable exposes interior
bend handles. **Edit cable path…** provides exact segment/bend coordinates and
**Collapse section**. Connector ends remain attached, core maps stay unchanged,
and paths are local to each drawing view. Moving both connector symbols together
translates all bends; undo restores exact geometry. Authored paths save under
project schema 38; older direct depictions remain readable without implicit edits.


Cable appearance is independently editable in the normal inspector: colour,
stroke width, line pattern and named style follow wire inheritance/reset rules.
Alt-click cable spans to nudge them together, including mixed wire/cable groups;
the path editor accepts exact shared X/Y offsets. Electrical core mappings remain
unchanged. Authored cable appearance saves with project schema 39 (decision 0170).


Object designation/caption text is independently selectable on drawing sheets.
Drag symbol, terminal and cable labels, or use the existing precise move controls.
Text remains live; owner geometry and electrical connectivity are unchanged.
Offsets follow their owner and are undoable and saved locally to each drawing
representation. Custom placements require project schema 40 (decision 0171).

The **Cable** drawing tool accepts any ordinary one-pin symbol. Use the symbol's
context menu to assign its detailed connector, then open **Project diagnostics**
to check the overview against its wiring. The wire and cable context menus also
support conversion between single-contact endpoints. See the
[single-contact overview workflow](drawing-workflows.md#draw-a-cable-between-ordinary-single-contact-symbols).
