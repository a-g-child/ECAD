# 0159: Schematic representation mirroring

Status: implemented; verification is recorded in the implementation checklist.

## Decision

Extend the existing registered Mirror selection action to complete placed symbols,
including mixed selections with artwork and standalone terminal anchors. Use the
existing vertical/horizontal axis and exact pivot controls. Reflections change a
representation's origin and local x/y reflection flags, leaving its immutable
symbol reference, pin mappings and electrical occurrence unchanged. Library bodies
are never republished to reflect a drawing occurrence. Rotation of placed symbols
and independent owned-pin transforms remain unsupported.

Reflect owned pin positions, leads, marker directions and label offsets. Artwork
text transforms its anchor while its glyphs remain upright, matching existing
annotation policy. Live engineering identifiers remain readable. Projected strokes,
artwork and anchor metadata share the same reflection in closed previews and committed
scenes; hit testing and snapping consume those projections.

One domain operation preflights every representation, then transforms the deduplicated
union of owned and selected standalone anchors in one routing pass. Routes with both
anchors selected reflect every vertex, retaining A/B identity and intermediate bends.
Boundary routes use the existing local endpoint adjustment and can reject invalid
geometry. Exact snapshots, including reflection flags, restore undo/redo and rollback;
applying the opposite reflection is never used as undo.

Projects with reflected representations use outer schema v34 and symbol schema v4.
The optional persisted reflection pair defaults to identity for older files. Older
schema envelopes reject reflection-bearing records, and decoded anchors must match
actual projected pin positions. Projects without reflections continue using the
earliest compatible envelope. Symbol libraries and bridge projections remain separate
from project persistence. Moving or explicitly adopting a new symbol revision retains
the representation's reflection.

## Revisit

Add a broader orthogonal orientation contract when placed-symbol rotation is
implemented. Picture mirroring requires its own appearance/orientation policy. Native
physical interaction and Windows/Linux execution remain separate host validation.
