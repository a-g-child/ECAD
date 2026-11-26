# Generic cable library and core authoring slice

The first local cable-type library is implemented. Open **Library → Cables** or **Edit → Cable library…**. It is independent of project cables, manufacturer part assignments and the symbol catalogue. The desktop opens a detached library pane with categories on the left, search results in the middle and the selected cable on the right.

## Authoring and organisation

Create user categories and nested subcategories with stable identities. For example, Data can contain Signal and Network; Power can contain Flexible or Installation. These are user labels, not built-in electrical classifications. Rename/reparent preserves identities; missing parents, cycles and case-insensitive duplicate sibling names reject. Removing a category requires moving all child categories and type memberships first, including removed types. No cable definitions disappear when a folder changes.

Each reusable cable type has a name and **1–128 cores**, matching the current project spare-core creation limit. Optional cable-level information includes description, manufacturer, part reference and datasheet/provenance text. These are descriptive values, not checked manufacturer part assignments or engineering capacity claims. Add tags for search and user-labelled key/value properties, such as Jacket material, Shielding, Outer diameter (mm), Flexibility class or Temperature range. Property labels are nonblank and case-insensitively unique; values are literal text, including any units the author chooses. They do not participate in DRC, cable compatibility or physical sizing calculations.

Attach up to four PNG/JPEG reference photos with editable captions. Imported content is fully decoded/validated through the existing image adapter. Images are embedded rather than linked to source paths, and each is bounded to 4 MiB compressed and four million decoded pixels. The library shares content-addressed images across immutable revisions, with a 64-asset / 24 MiB encoded library budget. Photos are reference information, not sheet artwork or physical geometry.

Enter a tag and press Enter to add its pill. Matching tags from saved, active cable types appear as you type. Click a suggestion or select it with the arrow keys and Enter. Hover over a pill or focus its remove button to reveal ×. Save also accepts the last typed tag. Tags are case-insensitively unique per cable.

Search combines case-insensitive terms across name, description, category path, tags, manufacturer/part reference, datasheet text, core count and custom property labels/values. All cables and selected category/descendant scopes are separate from expansion state: closing a branch must not exclude matching entries. Uncategorised and Removed are explicit scopes. Cable/category identities are logical; the explorer does not expose folders on disk.

## Cable specifications

Open **Construction and ratings** to enter the conductor material, insulation material, fire classification and nominal area per core. The option lists accept manufacturer-specific wording. Fire classification records the exact declaration, including any smoke, droplet or acidity suffix supplied by the manufacturer.

The area field preserves the entered metric size. The adjacent AWG selector shows the nearest nominal gauge between 40 and 4/0. Selecting an AWG calculates the nominal area and rounds it to the project's square-micrometre resolution. A nearby commercial metric size and AWG can have different areas. [NBS copper wire tables](https://nvlpubs.nist.gov/nistpubs/Legacy/hb/nbshandbook100.pdf)

**Show B2 reference current** looks up six exact nominal sizes from 1.5 through 16 mm². The figures assume one ungrouped copper multicore cable in conduit on a wall, three loaded conductors, and 30 °C ambient air. The conductor temperature limit is 70 °C for PVC or 90 °C for XLPE/EPR. The lookup skips unsupported sizes and materials. Real installation conditions, terminal temperature limits and manufacturer data determine the permissible operating current. This display has no effect on project validation. [Schneider Electric installation guide, Fig. G20](https://www.electrical-installation.org/enwiki/General_method_for_cable_sizing) and [IEC 60364-5-52, tables B.52.4 and B.52.5](https://webstore.iec.ch/en/publication/1878)

**Schematic appearance** assigns a functional class. SDI / Video, Data, Power and Control have distinct overview strokes. Users can name additional classes and change a class colour across the current workspace. The project saves the cable class and each workspace owns its palette. Individual conductor insulation colours and route styles have separate controls.

**Factory terminations** describes what is supplied on each end of a purchased assembly. For example, a BNC plug can be recorded at both ends of a video lead. Pin mapping, mating equipment and installed terminations belong to the project.

**Custom properties** supports named, collapsible sections. Add a category, enter its name, then add fields inside it or use a property's category selector to move it. Empty categories can be removed. The catalogue saves these groups and built-in fields with the selected cable type's revision in cable library schema v2. Existing v1 records open with blank specifications and their original property labels and values.

**Mechanical** records outer diameter and separate minimum bend radii for installation and continuous flex, all in millimetres. **Signal performance** records characteristic impedance in ohms and one attenuation measurement in dB per 100 m at a specified frequency in MHz. All fields are optional. Enter attenuation and frequency together to preserve the measurement conditions. These are datasheet values on the library revision; users can still keep additional measurements in named property categories.

## Publication, revisions and storage

**Save** starts a new cable at revision 1 and updates that working revision on subsequent saves. **New revision** closes the last saved version as a read-only snapshot and starts the next numbered revision with the fields currently in the editor. You can open a closed revision to inspect it, duplicate it or use it in a project.

**Duplicate** starts an editable copy of the selected save. It carries across the cable specification, category, tags, custom fields and photos. Change the name or conductor gauge and choose Save to create an independent type at revision 1. Revert discards the unsaved copy. Existing project cables keep the values copied when they were created.

Older catalogues with several saves per revision open with one entry per number. The explicitly recommended save takes precedence within its revision, otherwise the latest save is retained. Opening a file leaves it untouched. The next library write stores the compacted catalogue and its referenced photos.

Remove cable type hides a definition from normal browsing and creation while preserving every old body. Restore makes it available again. There is no permanent purge. Library publication is outside project Undo; preserving earlier revisions provides deliberate recovery without rewriting history. Native storage is `cables.json` in application configuration storage. The browser harness uses its isolated project test directory. Merely browsing an absent library does not create a file.

The versioned `ecad-cable-library` format separates persistence from domain and bridge DTOs. Versioned writes use canonical-parent destination/content observations, preserve immutable bodies and authored revision numbers, and coordinate cooperating writers with an exclusive sidecar lock. Missing/changed files, retained locks and failed writes/reloads retain the prior in-memory catalogue and typed browser input. Reload is explicit. This is optimistic conflict detection and cooperating-writer coordination, not a filesystem lock against arbitrary external editors or a complete durability guarantee.

Library edits carry the observed catalogue token and shared monotonic host input. Unsaved form fields protect selection changes, project operations and native lifecycle actions until saved/reverted. Wrong/future/unknown schemas, duplicate IDs/tags/properties, missing assets and invalid/cyclic category relations reject coherently.

## Creating a physical cable

Select an exact library revision and choose **Create cable from type…**. The existing Cables and cores form receives the copied name and core count. Apply copies the functional class to the new cable and each core’s physical description to its corresponding spare. A spare with unspecified area receives the cable type’s nominal area. Choose the real A/B device/subsystem overview endpoints, then Apply. All created conductors initially have both ends free. Preview remains automatic; one Apply creates the actual cable and real cores through the existing application command, and one Undo restores the complete prior project.

This first handoff is a **copy preset**, not an immutable project pin to the cable type. Cable library metadata/photos/custom fields remain in the catalogue; they are not silently written into project custom fields or a checked cable-part assignment. Factory connector descriptions stay with the library revision. Project pin assignments and physical connections remain explicit. Exact cable-type adoption/updates and richer occurrence provenance require a subsequent explicit contract.

## Core cross-section

Choose **Edit construction…** in the cable library inspector. The hierarchy, two schematic views and core schedule share one draft. Select a layer in either view to inspect it. Shift-select cores to edit their shared properties. Add an enclosing element around selected sibling cores or use the enclosure selector to move elements. Number cores and apply a repeating colour sequence from the toolbar. The schedule also supports Shift-click selection.

**Apply construction** returns the draft to the cable inspector. **Save cable to library** writes the working copy, and **New cable revision** creates a manual revision. Cancel discards the editor session. Existing flat types open with their saved core marks, stripes and areas under an outer jacket. A construction saved in schema v5 stores stable cable-local element identities and explicit screen bonds. The drawings are schematic. See the [construction editor design brief](cable-construction-editor.md) for the staged requirements.

In the schematic, right-click a grouped wire or cable and choose **Cables and cores…**. Select and edit its real cores, then Apply. One project Undo restores the previous values. Catalogue changes and project changes are independent.

## Further core work

- [x] Define per-core reference, ordered insulation colours and optional exact nominal area in numbered cable type slots.
- [ ] Edit core lists and shared attributes within a new immutable cable revision; preserve retained core identities rather than matching labels or row positions.
- [ ] Distinguish generic type fields from manufacturer cable declarations and real physical conductor ownership. Do not turn informational custom text into a checked rating implicitly.
- [ ] Define copied-versus-pinned project provenance and exact type instantiation/adoption. Resolve count changes, deleted cores, assignments, attached endpoints and all drawing views explicitly; preserve exact undo.
- [ ] Consider typed cable-level outer diameter, minimum bend radius, jacket/insulation, shielding/twist groups, ratings and physical-length intent after units, ownership and compatibility behavior are specified.
- [ ] Add catalogue exchange/multiple roots and native detached browsing only when their source, concurrency and lifecycle contracts are defined.

The [implementation checklist](implementation-checklist.md) records verification and actual platform limits. See [ADR 0155](decisions/0155-generic-cable-library-and-core-count-presets.md).

Choose **Add element → Optical fibre** in the construction tree to add a colour-coded optical core. Set the fibre type, grade and internal reference in Properties. Library counts include fibres. Creating a project cable copies the electrical cores into the schematic. An all-optical definition starts with zero electrical spares. Optical terminations are outside the current schematic model.
