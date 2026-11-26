# ECAD — Interactive Cable Construction Editor

## 1. Objective

Introduce a dedicated interactive cable construction editor that enables users to define, visualise and modify the physical and electrical construction of cable library definitions.

The editor shall replace the existing restricted core editing interface within the cable library property inspector.

The editor shall support conventional multicore cables, screened cables, twisted pairs, ribbon cables, coaxial cables, triaxial cables and hybrid cable constructions through a common extensible data model.

The graphical representation shall be generated from the cable definition rather than maintained as an independent drawing.

## 2. Integration with the cable library

The cable library shall remain responsible for cable classification, identification, manufacturer information, revision management and general cable properties.

Introduce an Edit Construction command that opens a dedicated, resizable cable construction editor.

The cable library property inspector should retain a compact, read-only construction preview and summary containing:

- Number of conventional cores.
- Number of electrically addressable screens.
- Number of core groups.
- Cable construction type.
- Overall dimensions, where defined.
- Construction validation status.

Detailed core and construction editing shall take place within the dedicated editor.

Changes shall be staged until the user applies them. Cancelling the editor shall leave the original library definition unchanged.

Existing cable revision management rules shall be respected.

## 3. Editor layout

The editor shall use the established ECAD desktop application design system.

The interface shall contain:

- Command toolbar.
- Construction hierarchy browser.
- Interactive cross-section viewport.
- Interactive longitudinal viewport.
- Context-sensitive property inspector.
- Validation and status bar.
- Apply and Cancel controls.

The construction browser and property inspector shall be independently resizable and collapsible.

The graphical views shall support stacked, side-by-side and maximised layouts.

Workspace preferences shall persist between sessions.

## 4. Construction toolbar

Provide graphical commands for:

- Add core.
- Add core group.
- Add twisted pair.
- Add screen.
- Add insulation or dielectric layer.
- Add jacket.
- Add drain wire.
- Add filler.
- Duplicate selected element.
- Remove selected element.
- Reorder or move construction elements.
- Apply construction preset.
- Undo and redo.
- Fit graphical views.

Commands shall be context-sensitive and shall only permit operations appropriate to the selected construction element.

## 5. Hierarchical construction model

Cable construction shall be represented through a hierarchy of physical elements, groups and enclosing layers.

Supported element types shall include:

- Cable assembly.
- Conductor.
- Insulated core.
- Core bundle.
- Twisted pair.
- Twisted group.
- Screen.
- Drain wire.
- Insulation.
- Dielectric.
- Jacket.
- Filler.
- Separator.
- Armour.

Each element shall have a stable internal identity independent of its display name, reference or position within the hierarchy.

The model shall support nested groups and multiple enclosing layers.

Screens shall be assignable to individual cores, groups of cores, existing screened groups or the complete cable.

The model shall not impose an arbitrary single-screen limitation.

Physical grouping and electrical connectivity shall be represented independently.

## 6. Core properties

Selecting an insulated core or conductor shall expose the relevant properties through the property inspector.

### Identification

- Core reference or number.
- Display name.
- Description.
- Optional manufacturer core identification.
- Optional intended function or role.

References shall support numeric and alphanumeric values.

### Conductor properties

- Nominal conductor cross-sectional area in mm².
- AWG designation.
- Conductor material.
- Solid or stranded construction.
- Strand count.
- Individual strand diameter.
- Nominal conductor diameter.
- Optional conductor resistance per unit length.

Metric area and AWG shall support linked conversion, with a clear indication of approximate equivalents.

The authoritative conductor size shall be preserved in its original specified format.

Conductor area shall not be assumed to define the actual external diameter of a stranded conductor.

### Insulation properties

- Insulation material.
- Base colour.
- Primary stripe colour.
- Secondary stripe colour.
- Stripe arrangement.
- Insulated core outside diameter.
- Insulation thickness, where specified.
- Optional printed core identification.

### Electrical properties

- Optional voltage rating.
- Optional current rating.
- Optional intended electrical role.
- Optional reference to applicable conductor standards.

Unspecified properties shall remain distinguishable from zero-valued properties.

## 7. Colour editing

Use the shared ECAD colour selector component.

The selector shall support standard cable identification colours, custom colours and recently used colours.

Provide a colour name and swatch rather than requiring hexadecimal entry.

Support:

- Solid colours.
- Single stripe.
- Double stripe.
- Two-colour identification.
- Printed or numbered identification.

Colour and stripe changes shall immediately update both graphical views.

Colour alone shall not determine the electrical function of a core.

## 8. Core grouping

The editor shall support grouping multiple cores into a defined construction element.

Supported arrangements shall include:

- Unstructured bundle.
- Twisted pair.
- Twisted triple.
- Twisted quad.
- Linear arrangement.
- Circular arrangement.
- Custom arrangement.

Groups shall support independent identification and construction properties.

Optional twist properties shall include:

- Twist direction.
- Lay length or pitch.
- Group diameter.
- Binding or separator material.

Individual core identities shall remain intact when cores are grouped or ungrouped.

## 9. Screens and conductive layers

Screens shall be first-class construction elements rather than Boolean properties.

Screen properties shall include:

- Screen reference.
- Description.
- Screen construction type.
- Conductive material.
- Coverage percentage, where applicable.
- Screen thickness or dimensions.
- Optional resistance per unit length.
- Associated drain wire.
- Electrical termination identity.

Supported screen construction types shall include:

- Braided screen.
- Foil screen.
- Spiral or served screen.
- Solid conductive layer.
- Other or unspecified.

The model shall support multiple physical screen layers sharing one electrical termination identity, such as bonded foil and braid.

It shall also support multiple electrically independent screen layers, as required by triaxial cable.

Electrical relationships between screens, drain wires and other conductive elements shall be explicitly represented rather than inferred from physical proximity.

## 10. Jackets, insulation and dielectric layers

The editor shall support multiple non-conductive enclosing layers.

Properties shall include:

- Material.
- Colour.
- Thickness.
- Inside and outside dimensions, where applicable.
- Optional temperature rating.
- Optional material or fire classification.

Supported jacket profiles shall include:

- Circular.
- Flat.
- Oval.
- Rectangular or ribbon.
- Custom or unspecified.

Dielectric layers shall be representable between conductive layers, including between independent triaxial screens.

## 11. Interactive cross-section

The cross-section viewport shall generate a graphical representation directly from the construction hierarchy.

The representation shall support:

- Individual insulated cores.
- Conductor and insulation boundaries.
- Different conductor sizes.
- Core colours and stripes.
- Nested core groups.
- Screen layers.
- Multiple concentric layers.
- Jackets.
- Drain wires.
- Fillers and separators.
- Core reference labels.

The user shall be able to:

- Select individual construction elements.
- Hover over elements to identify them.
- Multi-select compatible elements.
- Zoom and pan.
- Fit the complete construction to the viewport.
- Reposition cores in custom arrangement mode.
- Select enclosing layers independently of enclosed elements.

Selected elements shall be highlighted consistently without obscuring their defined colours.

The cross-section shall support automatic layout generation.

Supported layout modes shall include circular packing, linear arrangement, grouped arrangement, concentric arrangement and manual placement.

## 12. Interactive longitudinal view

Provide a side-on representation of the cable construction.

The longitudinal view shall support:

- Complete external cable appearance.
- Transparent or cutaway jacket.
- Stepped layer exposure.
- Exposed insulated cores.
- Exposed conductors.
- Screen and drain wire representation.
- Twisted pair representation.
- Nested screened groups.
- Multiple concentric conductive and insulating layers.

Provide selectable display modes:

- External.
- Cutaway.
- Exploded or stripped-back.
- Transparent, where practical.

The longitudinal view shall be generated from the same construction model as the cross-section.

Illustrative strip-back lengths shall not be treated as actual manufacturing dimensions unless explicitly defined as such.

## 13. Synchronised interaction

The construction tree, cross-section, longitudinal view and property inspector shall maintain a shared selection state.

Selecting an element in any view shall:

1. Highlight the corresponding element in the other views.
2. Expand its parent hierarchy where necessary.
3. Display its properties.
4. Enable appropriate contextual commands.

Property changes shall update both graphical views immediately.

The editor shall not maintain separate copies of graphical and electrical property data.

## 14. Geometry and dimensional accuracy

The editor shall support both schematic and dimensionally defined construction modes.

### Schematic mode

Generate a representative construction when detailed physical dimensions are unavailable.

This mode shall prioritise clarity, identification and editing.

The representation shall be clearly identified as schematic or not to scale.

### Dimensionally defined mode

Where sufficient dimensional information is provided, represent the specified conductor, insulation, screen and jacket dimensions proportionally.

Support independent nominal conductor area, conductor diameter and insulated core diameter.

Automatic packing shall not silently modify specified dimensions.

Overlapping elements or incompatible enclosing dimensions shall generate appropriate validation messages.

The editor shall not claim manufacturing accuracy where dimensional information is incomplete.

## 15. Construction presets

Provide editable presets to accelerate common cable definitions.

Initial presets should include:

- Circular multicore.
- Flat multicore.
- Ribbon cable.
- Screened multicore.
- Twisted pair.
- Individually screened twisted pairs.
- Coaxial.
- Triaxial.
- Hybrid cable.
- Empty custom construction.

Presets shall generate normal editable construction elements.

Presets shall not create separate incompatible cable data formats.

Users shall be able to save frequently used constructions as reusable templates.

## 16. Bulk editing

Provide efficient editing of cables containing large numbers of cores.

Support:

- Sequential core numbering.
- Reference prefixes and suffixes.
- Multi-core property editing.
- Bulk conductor size assignment.
- Bulk insulation material assignment.
- Automatic colour sequence assignment.
- Repeating colour patterns.
- Core and group duplication.
- Mixed-value indication.

Provide an optional tabular core editor for spreadsheet-style inspection and editing.

Changes made in the table shall remain synchronised with the graphical views.

## 17. Electrical termination model

Each electrically addressable conductor or screen shall have a stable termination identity.

This identity shall be available to downstream project-level cable assignment tools.

The system shall distinguish between:

- Conventional insulated cores.
- Electrically addressable screens.
- Drain wires.
- Bonded conductive elements.
- Non-electrical construction elements.

A screen may be electrically addressable without being counted as a conventional insulated core.

Cable construction shall not define project-specific connector pin assignments.

Screen bonding and drain wire relationships inherent to the cable construction may be defined at library level. End-specific grounding and termination decisions shall be defined at project level.

Existing cable instances shall retain stable conductor references when library display names or numbering are modified.

## 18. Validation

Provide continuous construction validation with human-readable messages.

Validation should identify:

- Duplicate core references within the relevant reference scope.
- Invalid conductor dimensions.
- Invalid insulation thickness.
- Missing required identification.
- Invalid parent-child relationships.
- Cyclic construction hierarchies.
- Incompatible screen and dielectric arrangements.
- Invalid electrical bonding references.
- Overlapping elements in dimensionally defined mode.
- Incomplete dimensional information.
- Changes that could invalidate existing project assignments.

Incomplete optional manufacturer data should generate informational messages rather than prevent library creation.

Errors, warnings and informational messages shall be visually distinguishable.

## 19. Persistence and revision management

Cable construction shall be stored as part of the versioned cable library definition.

Stable element identities shall be preserved when properties are edited or elements are reordered.

Duplicated elements shall receive new identities.

The application shall distinguish between:

- Editing a draft construction.
- Creating a new cable revision.
- Updating a project cable to a newer library revision.

Removing a conductor or screen that is referenced by existing project assignments shall require explicit impact handling.

Existing project cable instances shall not be silently remapped or modified by library edits.

Existing flat core-list definitions shall be migrated into the new construction model without losing core references or properties.

## 20. Shared interface components

Use the existing ECAD design system and shared controls.

The property inspector shall use:

- Numeric spin boxes with engineering unit suffixes.
- Inline selectors.
- Colour swatch selectors.
- Segmented icon buttons.
- Collapsible property groups.
- Context-sensitive fields.
- Consistent validation states.

Avoid large generic forms and unnecessary internal metadata.

Internal element identities shall remain available through an advanced diagnostic section.

## 21. Acceptance criteria

The implementation shall be considered successful when:

- Cable construction can be edited in a dedicated workspace.
- Individual cores can be selected and edited visually.
- Core colour, identification and conductor properties are immediately reflected in the graphical representation.
- Cross-section and longitudinal views remain synchronised.
- Multiple nested and independent screens can be represented.
- Coaxial and triaxial cables can be created without special-case data models.
- Twisted and screened groups retain individual conductor identities.
- Screen and drain wire termination identities are available to downstream electrical tools.
- Large multicore cables can be edited efficiently through bulk operations.
- Existing cable library and revision functionality is preserved.
- Schematic representations are clearly distinguishable from dimensionally defined representations.
- The editor uses shared application components and styling conventions.