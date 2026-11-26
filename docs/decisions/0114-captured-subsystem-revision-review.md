# 0114: Captured subsystem revision review

Status: accepted for bounded desktop adoption of already bundled electrical revisions.

## Decision

Register the unbound/remappable `project.subsystems.update` action for Edit, command search and the shared dispatcher. Capture actual pinned occurrences, labelled local ancestry and exact bundled revisions. Choose one occurrence and a same-lineage revision explicitly; there is no inferred latest revision, shared-library read, publication, import or automatic adoption. Local variants remain visible but cannot be overwritten.

Preview first projects source changes by definition-local identity, including immutable part catalogues and independent requirements/maps. It retains these differences when core adoption rejects an interface or other conflict. A validated closed application proposal captures the exact occurrence mapping and original session revision; it exposes read-only before/after occurrence maps, compatibility findings, unknown acknowledgements, added/removed identities and wire-number effects. Generic/empty assemblies remain visible. Source metadata and part declarations are observations, not editable fields or engineering certification.

Apply uses the registered action and one normal document transaction. It never allocates another mapping or re-resolves a source. Surviving identities, occurrence name/parent and other pins retain the existing adoption contract. External wiring, drawing references and all compatibility are validated by the same core path at preview and commit. Conflicts block Apply; resolve them explicitly outside the review. Exact catalogue, state and number rollback/undo use the existing headless implementation.

The strict retained Begin/Draft/Preview/Commit/Cancel protocol shares the existing review mechanics while keeping its payload distinct from persistence. Choice changes immediately revoke the UI token and queue bridge draft invalidation. Matching invalid previews revoke old proposals; foreign reviews cannot alter them. Snapshot recovery restores submitted choices after live webview reload and requires fresh preview. Native dirty/chooser guards, tool exclusion, input replay protection and IME/repeat handling include this review. Cancel commits nothing. These drafts remain session-local, not crash recovery.

Project v31/body v9/library v7 remain unchanged. This slice adds no durable catalogue browser, source publication/import/placement, local-variant merge, cross-lineage migration, multi-occurrence desktop update or automatic interface resolution. Revisit the capture and revision contracts when adding these workflows.
