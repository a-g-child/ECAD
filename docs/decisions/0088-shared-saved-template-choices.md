# 0088 — Shared saved-template choices

Status: implemented; current verification and unavailable gates are in the capability checklist.

## Decision

New-sheet creation, existing-sheet reassignment and Project properties creation defaults share one saved-body chooser. Show exact definition/revision/variant strings, source availability, oriented paper dimensions and a saved-layout preview using explicit field placeholders. Same-name choices remain distinct; UUID order is only a deterministic tie-breaker and never publication order. All current templates support all sheet roles. Retained legacy layouts remain visible when assigned but unavailable for new assignment.

Read project bundles and the local library independently of the authoring publisher. Reading choices cannot open or mutate a template draft, advance a publisher's observed write version, publish, import, dirty a project or clear redo. Missing/unreadable libraries show availability information alongside usable project bodies. If a library conflicts with an immutable project revision, report it and expose project copies only; do not substitute the conflicting body or import unrelated library content from that observation.

Retain one bounded chooser observation containing exact complete bodies, an opaque token and the original project session revision. A later chooser supersedes its token. Normal UI Preview/Apply requests name it; stale sessions/tokens reject. Programmatic project-only callers remain compatible. Library selection resolves the retained observation rather than rereading a changed file or borrowing unsaved editor content.

Sheet previews reuse the existing closed import+assignment command batch, preserving sheet identity, number/title, explicit/inherited intent, placement, source geometry and electrical content. Only the selected revision is imported. Commit consumes the closed preview even if the source library disappears. Undo restores exact assignments and removes only newly imported unused bodies.

Project properties import the explicitly selected default revisions with metadata and per-role defaults in one validated transaction through the existing dispatcher. Defaults affect future sheets; existing sheet/document pins remain unchanged. Equal imports and unchanged defaults are no-ops. Invalid fields, missing variants, stale targets and cancelled dialogs leave the project/history intact. No persistence schema change or new action/shortcut is needed.

## Scope and revisit conditions

Duplicate/Save as new requires its own variant/field identity policy and remains next in R2. Bulk adoption, custom sheet-field value mapping, standards provenance and sample-data editing remain separate work. Preview work may need bounded lazy loading for measured larger catalogues; no new performance/capacity claim is made here.

## Evidence

Bridge regressions cover read-only captures, reassignment/default imports, failed and cancelled operations, superseded/stale observations, source disappearance, immutable conflicts, exact undo/redo and offline project reopening. Real Rust-backed Chromium workflows cover the shared UI, explicit saved identity/preview, cancellation, future defaults, unaffected sheet pins and offline bundled choices. Existing sheet/template/project-properties workflows remain part of the UI gate.
