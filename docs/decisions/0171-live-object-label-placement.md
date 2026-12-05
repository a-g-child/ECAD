# 0171: Selectable live object labels

Status: accepted, 2026-11-30.

Symbol designations, terminal captions and cable designations are independently
selectable drawing targets. Their text remains a projection of the existing owner;
moving a caption never creates literal annotation text or changes a device,
terminal, conductor or cable identity. Standalone annotations keep their existing
workflow. Definition-local pin identifier layout remains separate from occurrence
placement.

`ObjectLabelOwner` addresses a symbol representation, terminal anchor, or exact
view/cable depiction. `ObjectRef::ObjectLabel` is a derived identity, not an extra
physical object or newly allocated persisted label. Scene projection exposes one
text row for each visible caption, retains its live owner text/appearance, and
suppresses the duplicate inline caption. Parent records remain the owners of body,
pin and route geometry. Source lookup and renderer parent lookup use local maps
rather than scanning the entire scene separately for each caption.

Each owner stores a signed integer-micrometre caption offset. The displayed text
anchor is the existing default anchor plus that delta. Symbol defaults use the
representation origin and text height; terminal defaults use the current pinned
pin presentation or standalone terminal caption position; cable defaults use the
midpoint of its attachment origins, 2 mm above it. Half-micrometre midpoint ties
round down. Offsets use document axes; glyphs stay upright. Translation of an owner
carries its label; mirroring retains the user delta and the owner's existing
default-presentation rules. Explicit caption transforms change its text anchor.

Move/drag, exact numeric positions, grid snapping, previews, cancellation and
history use the existing layout registry/action/dispatcher. The original revision,
selection and closed proposal remain authoritative. Caption movement emits normal
property commands. PropertyState retains the literal offset, so Undo does not
recompute a historical position from a new owner location. Selecting both an owner
and its caption deduplicates their movement; independent caption commands follow
owner layout commands and use the final base. Coupled previews include affected
captions and preserve their original metadata. Owned pin caption movement is
allowed while independent owned-pin electrical geometry movement remains guarded.

Removing a symbol captures non-default owned pin caption offsets in its localized
inverse. Restore rebuilds the representation and then its exact offsets as one
transaction; no detached caption records remain. Label-only deletion cannot fall
back to electrical owner deletion. Text inspection explains that the owner must
be renamed to change a live caption.

Project schema 40 stores sparse `caption_offset_um` values on symbol occurrences,
terminal anchors and cable depictions. Default offsets are omitted, retaining
older field-free serialization. Older headers containing the new record fields
reject rather than dropping data. Published symbol bodies, physical cable data
and shared libraries do not change. Exact coordinate checks reject invalid user
offsets and owner moves before mutation. Legacy defaults beyond exact coordinate
bounds retain display-only fallback rendering; explicit offsets must be valid.

Bridge target IDs encode typed owner identities as strings, including the exact
view for cable captions. The strict frontend reader admits only these three
caption-owner forms; normal object IDs still require their canonical format.
Captions remain excluded from physical object/report counts.

Revisit for independent caption typography/visibility, route-span anchoring,
additional owner kinds, automatic label arrangement or richer text orientation.
