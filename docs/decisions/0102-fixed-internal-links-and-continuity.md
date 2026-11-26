# 0102 Fixed internal links and continuity observations

Date: 2026-11-19

Status: implemented headlessly; verification and platform limits are recorded in the [capability checklist](../implementation-checklist.md#recorded-verification).

## Decision

Implement the first slice of the [topology contract](../electrical-topology.md) as fixed links stored in their owning device body. `InternalLinkId` is device-local; the complete project identity is `(DeviceId, InternalLinkId)`. Placing a reusable occurrence retains each local link ID and remaps its device and terminals. This yields independent placed link identities without extending every instance mapping with a redundant device-owned identity namespace. Expansion budgets count links as materialized objects.

A link contains at least two distinct real terminals of that device. Constructors reject duplicate members and foreign terminals. Project insertion/removal checks the existing indexed device ownership, so pinned source structure remains read-only. Commands retain exact link bodies as localized inverses; failed batches restore ownership/provenance and redo/checkpoint state. Device/terminal label reconstruction retains links. Removing an otherwise unreferenced device removes its contained links with its exact body; undo restores them together. There are no external link references or drawing representations in this slice.

`ConnectionReport` separately exposes every fixed link and its membership while retaining real wire endpoints and all attached ends. `ContinuityReport` captures that physical snapshot and computes deterministic components over terminal, conductor and device-scoped link vertices. Each conductor joins only its actual attached terminals; each link joins only its declared members. Isolated terminals and both-free spares remain distinct components. Iterative traversal uses star edges for links, avoiding pairwise expansion. The captured physical records retain A/B multiplicity and the relations needed to explain connectivity. Components have no persistent net IDs, potentials or inferred remote destinations.

Currentness uses the existing project/session revision contract, including undo to equal contents and reopening. The separately selected headless fixed-link CSV v1 writes one row per declared terminal with format/project/device/link/terminal identities and offers guarded current-value and explicit historical encoders. Existing legacy, numbered and physical connection CSV formats keep their headers and meanings. This is no desktop export action or installed UI tool.

## Persistence and reuse

Project v23, reusable body v5 and subsystem library v3 carry optional device-local link arrays, ordered by link ID and terminal ID. Missing arrays mean no links. Present null, duplicate IDs/members, invalid references, unknown fields and unsupported envelopes reject before a live document can be replaced. Older envelopes cannot carry the new fields or newer bundled bodies. Projects/catalogs without links retain their earlier canonical capability choices; clearing the last local link does not downgrade bundled immutable source bodies.

Nested symbol schemas v1–v3 are also accepted inside project envelopes v20–v23, while their own content checks remain strict. The older exact outer-version check would reject a symbol-bearing project once numbering or fixed links selected a newer envelope; a regression covers their coexistence and rejects future symbol versions.

Source equality includes complete device link bodies. Adoption remaps/replaces the selected occurrence's device bodies and preserves surviving device-scoped link identities; other occurrences stay pinned. Source review reports changed devices, and the immutable bodies expose the exact changed link memberships. Make local retains ancestry, and rollback/undo restores exact pin state. Publication still occurs outside project undo.

## Limits and revisit conditions

This slice has no junction/splice classification or authoring, installed terminal bridges, cable pairs/screens/bonds, persistent net names, conditional contacts or electrical simulation. It exposes application commands rather than a new desktop action. Register any future user operation with the existing shared action dispatcher and captured review protocol.

Continuity snapshots copy the existing physical report and build ordered adjacency and component indexes. No scale target or memory budget is claimed; profile representative high-degree fixtures before caching or introducing incremental connectivity. Revisit device-local link identity only if a concrete workflow needs a link to retain identity when moved between device owners; that would be an explicit identity migration, not a label match.
