# 0155: Generic cable library and core-count presets

Status: implemented, 2026-11-23. First bounded cable/type slice following the UI workflow audit. Detailed user contract and follow-up tasks are in [cable library](../cable-library.md).

## Decision

Introduce a generic cable-type catalogue independent of physical cable occurrences and checked manufacturer part declarations. Requiring manufacturer/order-code/explicit core maps merely to save a cable name/count would gate generic-first authoring. Conversely, reusing symbol bodies or untyped UI preferences would misrepresent electrical identity and authoritative library data.

Use typed cable definition/revision/category IDs, validated immutable cable-level bodies and mutable category/tag/description/removal metadata. Core count is 1–128, matching the bounded existing spare-core creation command. No speculative empty per-core model or guessed engineering attributes are added. Optional named literal properties, manufacturer/part/source descriptions and embedded reference photos meet cable-level cataloguing needs while retaining a clear boundary from typed electrical compatibility.

Reuse the established headless catalogue/publisher/versioned-store pattern and concrete canonical-path/sidecar/staged-file protocol. Closed revision bodies and numbers are immutable. Save updates body plus catalogue metadata coherently; all in-memory state/version replacement follows successful storage. External publication remains outside project undo. Photo imports reuse fully validated portable image assets and store deduplicated content addresses. DTOs, persistence and model remain separate.

The first browser is an explicit main-window three-pane library surface with nested user categories, a scoped/searchable definition list and exact-revision details. Add meaningful tags/properties rather than numbered generic property slots. Save and Revert retain current form intent; stale catalogue tokens, pending fields, text/IME input, rejected publication and normal native lifecycle protect it. Remove/Restore are soft catalogue actions. Public operations are registered centrally and use the common input/dispatcher path.

Create cable from type captures one exact body, then hands only copied name/count to the existing cable review. Explicit real overview endpoints and actual free-core creation retain their existing validation/history. Browsing/publication cannot mutate a project; the final project Apply is one exact undoable edit. It does not establish a persistent type pin, manufacturer assignment, per-core map or automatic update relation. Those must be designed alongside actual core editing/adoption rather than inferred from a descriptive library entry.

## Manual revision numbering

Routine saves replace the working body under its existing number. A fresh body identity invalidates stale editing targets. New revision freezes the previously saved state and starts the next number with the submitted fields. On reading a legacy save log, validate all entries and retain the recommended body for its number and the latest body for each other number. Re-encode on the next library write. Project cables use copied values, so removing intermediate library saves requires no project migration. Revisit if projects acquire persistent library pins.

## Verification and revisit conditions

Domain regressions cover category movement/cycles/conflicting siblings, immutable numbering/history, tags and invalid counts/named fields. Adapter regressions cover deterministic strict round-trip, validated photo content, unsupported/unknown/duplicate data, history retention, external conflict and retained locks. Bridge regressions cover independent project state, captured tokens, raw invalid input, pending/replay protection, failed reload/publication and exact-revision copy into real project core creation with one Undo. Browser acceptance covers the explorer, nested categories, metadata/property search, photos, prior revision choice, validation recovery and project handoff.

No project schema changes or automatic topology/manufacturer mutations are introduced. The v1 standalone catalogue can evolve with an explicit migration when per-core bodies arrive. Subsequent work must preserve referenced core identities, source ownership, exact adoption and all-view endpoint semantics. Catalogues have bounded photo payloads but no large-catalogue responsiveness guarantee. The current main-window browser is deliberate; native detachment, external roots/exchange and physical native/other-platform interaction remain separate work. Aggregate gates are recorded in the implementation checklist.
