# 0097 Electrical field ownership and wire numbering

Date: 2026-11-18

Status: accepted design; manual numbering is implemented in [ADR 0098](0098-manual-project-wire-numbers.md). Physical fields/core marks are implemented in [ADR 0099](0099-physical-conductor-fields-and-core-marks.md); reviewed batch numbering is implemented in [ADR 0100](0100-reviewed-batch-wire-numbering.md).

## Decision

Wire numbers are optional project-owned occurrence parameters keyed by existing conductor identities. They are exact text and unique across the real conductors of one project. They label physical conductors independently of terminations, nets, cable membership and drawing representations. Published subsystem bodies do not contain project wire numbers; repeated placements start unnumbered.

Permit this one property on pinned conductors without Make local, extending the current root-name/parent occurrence parameters narrowly. Compatible adoption retains numbers by surviving placed identity. Physical colour, nominal area and core mark remain source-derived conductor-body fields subject to ordinary pinned ownership. Core marks have cable-local uniqueness and survive transfers; nominal area uses exact integer square micrometres. Graphical styles and electrical attributes remain separate.

The [detailed contract](../electrical-fields-and-numbering.md) defines validation, batch review, source lifecycle, schema/report compatibility and acceptance. Implement manual numbering first through the existing property workflow. Add physical values and batch numbering only as working slices, with their required migrations and tests. Preserve legacy fixed-header CSV encoders and expose numbering through an explicitly selected extended format.

## Reasons and consequences

A source-owned globally unique wire number would make repeated subsystem placement conflict or require changing the published design for each use. An occurrence parameter lets each consuming project number its equipment while retaining the source's topology and engineering content. Storing numbers as view text would allow representations and reports to disagree. Treating cable display order as a core number would change physical meaning when membership changes.

This requires project parameter validation and exact lifecycle handling beyond adding a string to `Conductor`. Property access, full validation, load/save, adoption/removal, reports and undo must agree on ownership. Existing blanket pinned-field guards must gain a precise exception, without opening source-derived fields. Batch swaps require final-map validation rather than sequential property assignments.

## Revisit conditions

Revisit project-wide uniqueness when a concrete harness/customer workflow requires several conductors to share a printed number. Such a workflow may need a separate circuit/net identifier or end marking; it must not repurpose the conductor ID. Revisit physical colour and area representations when controlled catalogues, AWG, manufacturer data or cable type adoption need provenance and compatibility rules. Revisit occurrence parameter storage/indexing after measurements or additional real parameter types justify it; do not introduce a generic override framework now.
