# 0094 — Reviewed cable/core assignment

Date: 2026-11-18

Status: implemented; current verification is recorded in the capability checklist. [ADR 0095](0095-reviewed-spare-core-creation.md) extends this initial grouping-only workflow with explicit new spare conductors.

## Physical identity and explicit ownership

File → Cables and cores, Edit and command search open one project-wide review. It creates a new cable, edits an existing designation/ordered overview endpoints and complete membership, or explicitly removes a grouping. Devices, subsystems and existing conductor identities are selected by typed identity. Cable A/B corresponds to each conductor's actual A/B attachment; names, geometry and terminal display numbers never infer or reverse that ordering.

The first visible cable workflow groups existing conductors. It does not create physical wire numbers, core ordinals, capacities, colours, cross-sections, manufacturer types or new spare conductors. Existing free ends and empty cables remain valid drafts. Device endpoints require actual owner compatibility; subsystem endpoints require real exposed terminals. Changing grouping never changes terminal attachments, anchors, appearance or route geometry in any view.

Selecting a conductor already in another cable requires explicit transfer approval for exactly that conductor. Missing or extra approvals reject. The source cable retains its identity, designation, overview endpoints and remaining members, including when empty. Removing members makes those existing conductors standalone; removing a whole grouping does the same without deleting its cores. No cable is silently stolen or merged.

## Closed application proposal and exact history

The application computes exact changed cable bodies and omits identical bodies. Commands remove all changed existing groupings before inserting their revised bodies, satisfying unique membership throughout. Validate the complete candidate with the existing ownership, cable endpoint, hierarchy/interface and pinned-instance rules. A transfer from a pinned source, edits to a pinned grouping or grouping incompatible pinned content reject without changing the session. Make local remains a separate explicit operation retaining source ancestry.

One Apply dispatches the retained commands at the original runtime session/revision. It never re-reads membership, reallocates identities or re-plans transfers. Undo/redo restores exact source/target cable membership, labels and empty groups. A no-op has no commands and preserves redo. Existing command rollback preserves state on failures. Connection reports read real cable/core identities and count conductors once regardless of route count.

A new cable identity is allocated and checked for collision on Begin, then retained through all previews; cancellation does not add it to the project. The review captures existing cable IDs and rejects arbitrary foreign target IDs. Published definitions and library IO remain outside this workflow.

## Review, lifecycle and UI

The strict nested cable request DTO is separate from storage and internal model objects. Each preview invalidates prior tokens before parsing its edit, including malformed/duplicate membership or transfer data. Only a complete validated candidate receives an Apply token. Cancellation matches the current review and commit/cancel use the shared monotonic input stream, including replay rejection.

Before/after summaries include every changed source and target cable, their endpoints and complete member identities. Typed input stays in the dialog after rejection. Editing disables target switching until Apply/Cancel so it cannot silently replace a draft. Retained review state protects native close/quit, New/Open/Save as, unrelated direct requests and editor switches even before Preview. Failed commits keep the review and require a fresh proposal.

The feature uses existing cable persistence records and codec version selection; it introduces no new schema version or dependency. The large central bridge request/response envelope retains only a typed nested family; protocol behavior and cable DTOs live in cohesive separate modules. This reviews and continues the envelope exception from ADRs 0091/0093; revisit it when another host protocol family is added.

## Remaining electrical scope

Creating new spare conductors, numbered core positions/cable capacity, engineering fields, manufacturer compatibility and cable overview drawing representations need separate contracts. Current grouping is not manufacturer assignment. Electrical retermination remains the explicit all-view endpoint review from ADR 0093; release a core first when its current cable constraints would forbid a new terminal assignment. Bulk topology swaps, junction/splice/shield/pair/bridge semantics and automatic routing remain separate.
