# 0095 — Reviewed spare-core creation

Date: 2026-11-18

Status: implemented; current verification is recorded in the capability checklist.

## Meaning and scope

Cables and cores now offers **New spare cores**, an explicit additive count defaulting to zero each time a cable is opened. Each accepted spare is a real `Conductor` with both A/B terminations absent and membership in the reviewed target cable. It has no drawing route, placeholder terminal, physical wire number or ordinal. Existing conductors and every view's geometry remain unchanged. Later termination uses the existing explicit endpoint review.

The count creates at most 128 new conductors per Apply. This is a bounded operation, not cable capacity or a limit on existing membership. Larger, negative, fractional, empty or overflowing inputs reject; data is never truncated. Reopening an existing cable starts at zero new additions and presents its already created spare conductors as ordinary members.

## Pending identity and closed proposal

The bridge lazily allocates a checked pool of fresh conductor identities within the captured cable review. Preview takes the requested prefix of that pool and displays the accepted IDs explicitly. Repeating Preview does not regenerate them. Shrinking/growing the pending count retains the pool, so restoring a count restores the same uncommitted identities. The sorted display order is not a physical core number.

Only the active prefix enters the closed candidate. Allocations, failed proposals and cancellation create no authoritative objects. A new review receives new identities. Existing clients omitting the additive count retain zero-addition behavior. Arbitrary absent conductor IDs still cannot be introduced through the ordinary membership list. Invalid previews invalidate older tokens before parsing, and commit never reallocates identities or re-queries current membership.

## Application commands and exact history

The headless spare-creation API requires a bounded set of fresh IDs, each present in the desired cable membership. It rejects reused or unlisted IDs. The application prepares `InsertConductor(id, None, None)` commands followed by the existing validated cable grouping/transfer commands. All commands share one whole-project-validated candidate and one dispatcher transaction at the original runtime revision.

Undo first restores cable membership, then removes exactly the newly created conductors. Redo recreates the accepted identities and exact membership. Existing core transfers and new additions can be applied atomically, retaining empty source cables. Zero-addition no-ops preserve redo. The existing pinned ownership rules still apply; adding to a pinned cable requires explicit Make local first, with historical ancestry retained through undo.

Retained cable review lifecycle, direct-request guards, monotonic input/replay checks and matched cancellation protect pending counts and identities. Rejected or failed proposals retain the dialog input. Removing a cable grouping ignores pending additions and retains all existing conductors; dropping a count never deletes already committed spares.

## Reports, storage and remaining work

Reports count the new physical identities once, including both free ends, regardless of drawing copies. Existing conductor/cable storage records already represent this state, so no new persistence schema or dependency is introduced. Spare status is derived from actual terminations rather than a new permanent boolean flag.

Physical numbering, colours, cross-sections, capacity/typed cable definitions, manufacturer mapping, junction/splice/shield/pair/bridge semantics and cable overview rendering remain separate contracts. This extends the existing-core workflow in ADR 0094; it does not select those engineering semantics implicitly.
