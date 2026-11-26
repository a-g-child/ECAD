# Symbol library and editor completion plan

The detached library and main-workspace symbol editor are implemented, including catalogue management, retained drafts, shared artwork/pin tools, thumbnails and selected-sheet revision adoption. This document owns the interaction contract; [current capability/evidence](implementation-checklist.md) and [remaining work](roadmap.md#follow-through-within-established-editors) are maintained centrally. The user’s chosen boundary is library detached, editor in the main workspace.

## Intended workflow

Use the Library ribbon’s single Symbols entry to browse a persistent library in a separate window. Drawing owns placement controls; right-clicking a placed symbol offers exact-revision Edit symbol. Search or select a category, switch between list and thumbnail results, inspect a symbol, then choose Edit or Place. Edit opens or activates that definition's draft tab in the main workspace. Place returns to a captured drawing destination with the existing reviewed placement and terminal-mapping workflow.

The library and editor are two levels of one workflow:

| Level | Responsibility | Main actions |
| --- | --- | --- |
| Library browser, detached | Find and organise published definitions and inspect exact revisions | Search, browse categories, list/thumbnails, preview, New, Edit, Duplicate, Remove/Restore, Place |
| Symbol editor, main workspace tab | Draw reusable artwork and create/edit local connection points | Draw, select, reshape, arrange, edit pins/text, validate, Undo/Redo, Save revision |

Connection points in the definition are local pins. Mapping them to real device terminals happens during project placement. Drawing a graphical line inside the editor does not create an electrical conductor or join pins electrically.

## Existing foundation and gaps

Working today: project-bundled immutable symbol bodies, variable pin counts and complete terminal mappings, retained symbol drafts/tabs with independent histories and per-tab selection/view boxes, direct pin/path/vertex manipulation, identified path/ellipse/text artwork, mixed selection/arrange, pin-facing/lead/marker presentation and movable identifiers, independent exact draft history, shared grid preferences/snapping, visual placement previews, and offline project reopening.

## Library window layout

Use a modeless browser that can stay open beside the drawing. Opening it again focuses the existing library window. The first native implementation has one library window; browser/unsupported hosts reuse the same browser component in an in-app surface.

```text
Symbols                                      New  Edit  Duplicate  Remove
Search symbols…                              List | Thumbnails
┌─────────────────────┬─────────────────────────────┬─────────────────────┐
│ Library / categories│ Selection results           │ Selected preview    │
│ All symbols         │ Name, category, pin count,  │ Artwork + pin labels│
│ Built-in            │ recommended revision        │ Name / description  │
│ My library          │                             │ Tags / revision     │
│   Categories…       │ Same selection in both modes│ Edit        Place   │
│ In this project     │                             │                     │
│ Removed             │                             │                     │
└─────────────────────┴─────────────────────────────┴─────────────────────┘
```

- Tree nodes represent library sources and user categories. Categories use stable identities, support nesting, and are independent of filesystem paths and symbol identity. Validate missing parents, cycles and conflicting sibling names. Moving a category or symbol does not change its definition ID.
- Search filters both the tree and results: retain matching ancestors, show result counts, and restore normal expansion after clearing the query. Search name, description, tags, category path and pin labels; combine terms predictably with case-insensitive matching.
- Distinguish All symbols, the selected category and its descendants, and the selected source. Show the current search scope. Search must not silently exclude an unopened branch.
- List and thumbnail modes share one query, sorting, selected definition/revision and command availability. Mode/selection are shared across browsing views. Persisting custom split widths and exact revision selection across restarts remains polish; do not imply all preference restoration is delivered.
- List columns start with name, category, pin count, source and recommended revision. Thumbnail cards show a consistent fitted symbol/pin preview, name and pin count; selecting a card opens the larger preview.
- Default results show one row/card per definition at its recommended revision. The tree expands from categories to definitions to exact numbered revision leaves, with a Recommended marker. Selecting a leaf synchronises list selection and the preview; list results retain one row per definition.
- Built-in content is read-only with Duplicate to My library. In this project is a clearly labelled view of bundled bodies, including bodies unavailable externally; users can explicitly publish/copy them into their library.
- Keyboard tree navigation, search focus, result movement and Enter/double-click Edit must work in both modes. Place remains a distinct explicit command. Provide loading, empty, no-results, unavailable-source and write-conflict states.

## Storage, revisions and removal

The headless symbol catalogue and versioned library store/publisher follow the template/library ownership contracts. Reuse symbol body validation and reusable DTO/encoding patterns without mixing symbol and subsystem catalogues or serialising domain structs directly. One portable local library file is supported; multiple writable external roots remain a separate extension.

Published bodies remain immutable and keyed by definition/revision identities. Category membership, tags, description and removal state are catalogue metadata. The symbol's published name follows its revision, as in the existing body model; editing that name publishes a revision. Duplicate creates a new definition and fresh local pin identities. Editing a definition preserves surviving local pin IDs.

Saving to the library and saving/importing into a project are distinct operations. Library publication is outside project Undo. Successful publication updates the editor's library checkpoint; failed writes preserve draft/history and the observed store version. Use strict versioned persistence, staged replacement, optimistic content checks and cooperating-writer coordination. Do not silently overwrite external edits or steal retained locks.

Initial Remove means moving a definition to Removed, with an explicit Restore action. Hide it from ordinary browsing and new placements while retaining published revision bodies and existing references. Removing a category requires an explicit move/uncategorise choice for its children; it must not silently remove definitions. Permanent purging is a later maintenance operation. Known-use discovery can inform a review but cannot establish that no external project uses a symbol.

Projects keep bundled exact revisions and continue to reopen offline after library removal or loss. A new recommendation never updates existing placements. An explicit update review must check surviving pin identities and changed/added/removed mappings before a consuming project adopts a revision.

## Editor completion

Keep editing in the main workspace, using the common tabs, shell panes, inspector, action registry and grid modules. Symbol drafts now use retained sessions keyed by definition and opening base revision. Reopening the same draft activates its tab; different symbols can remain open independently, each with its own history, selection, camera, dirty state and validated preview tokens.

The editor now supports identified paths/ellipses/text, stable local pins, whole-object/vertex/pin selection, mixed groups/arrange, Delete/duplicate, facing/leads and exact independent history. Common text/primitive modules supply artwork behavior; editor adapters own coordinates/commands. Structurally valid unfinished drafts are separate from strict publishable bodies, with navigable diagnostics. New starts blank; Duplicate starts from published content.

Shared grid preferences/snapping are active, defaulting to 1 mm with snapping enabled unless saved preferences override it. Footer settings and Symbol → Grid… use the common grid controls. Exact numeric input/Alt bypass snapping. Circle/square/triangle/pill markers and relative identifier X/Y offsets are definition-owned presentation; labels can also be dragged. Marker/label changes preserve terminal positions/mappings. See [ADR 0085](decisions/0085-symbol-connector-graphics-and-identifier-placement.md).

Save revision, Save as new symbol and Discard are distinct. Save as new generates a fresh definition with an explicit local-identity mapping; editing a lineage preserves surviving pin IDs. Unfinished drafts are session-local; persistent draft files/restart recovery are not implemented.

## Detached-window integration

Do not run a second copy of the full project workspace against the current single-active-editor bridge. The library needs its own browser frontend entry/component and library queries; it must not change the active drawing/editor session merely because a tree item is selected.

- Keep one authoritative host application state. The detached browser reads the catalogue; editor sessions and project documents retain their existing ownership. Share exact body projections/renderers, action definitions and publication services.
- Route commands with explicit window role, library/definition/revision identity and editor/project context. Share one host-coordinated monotonic input stream across windows and native actions; independent frontend input counters are insufficient.
- Edit captures an exact base revision and opens/activates the main-window draft. Saving broadcasts a revisioned catalogue-change notification; browser windows refresh their projections without overwriting an unrelated draft.
- Place shows its destination project/sheet. Capture that destination and the exact selected body when the placement intent is accepted, then revalidate before importing/placing. If there is no drawing destination, require selection of one; never place into a later unrelated sheet. Import plus occurrence creation remains one project transaction.
- Closing the browser closes that window without quitting or prompting to save an unrelated project. Application quit checks project and editor drafts, including in-flight publication. Native close handling and capabilities now distinguish main and library window roles.
- Retain native library window bounds and clamp restored bounds to available displays. Keep the browser usable without opening a project. Actual native window focus, routing and close behavior need host validation; browser tests alone do not prove native multi-window correctness.

## Revision adoption and remaining extensions

Selected-sheet adoption is implemented: Drawing → More… → Review symbol revision captures same-definition occurrences and an exact replacement body. Review artwork/pin changes, complete real-terminal maps and route effects before committing import/adopt atomically. Unselected occurrences remain pinned. New/replaced pin IDs require explicit mappings to existing terminals; count mismatch is blocked. See [ADR 0084](decisions/0084-explicit-symbol-revision-adoption.md).

Remaining scope belongs in the [roadmap](roadmap.md#follow-through-within-established-editors): custom split widths/restarted revision selection, project-wide usage/adoption review, multipart/subset maps, device-terminal topology changes, durable drafts and multiple external library roots. Do not infer electrical roles/ratings from UI-only pin fields.

## Acceptance and verification

Protect the complete flow: blank draft → artwork/pins/identifier placement → validate/publish → category/search/list/thumbnail selection → exact edit or captured placement → second revision → reviewed adoption → save/reopen offline. Verify independent histories, immutable old bodies, removal/restore, failed/conflicting writes, stale/closed destinations and exact undo.

List and thumbnail modes must share result identity, sorting, selection, availability and fitted rendering. Bound thumbnail work/cache by immutable revision; test long names, deep trees, keyboard navigation, empty/no-results/removed states and reproducible larger catalogues before adding indexing complexity.

Use the [verification profiles](testing-strategy.md#local-check-profiles). The [checklist](implementation-checklist.md#recorded-verification) records core/browser/native-host results and actual Tauri smoke separately. Native DOM automation does not establish physical pointer/IME/accessibility or Windows/Linux acceptance.
