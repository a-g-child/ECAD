# Revision-checked desktop wire-list export

## Context

The engine already produces identity-based connection reports and deterministic CSV. The desktop connection table had no file export, leaving the smaller two-device workflow incomplete. Native choosers are asynchronous and must not export a later project or stale values under a current-value label.

## Decision

Register `reports.wires.export` as an unbound document action shared by Reports, the connection-panel button and command search. The application requests host export; the bridge retains one immutable electrical report with its original session revision and an opaque one-shot token. A new export replaces the previous retained request.

Native code opens a CSV save chooser without holding the controller lock. After selection, validate the main webview client, consume a globally allocated input, recheck the captured report against the live project session, and encode/write under the host lock. Cancel produces no bytes. A changed/reopened project requires a fresh export even when Undo returns equivalent content. Exports never save the project or create history/checkpoint changes.

Browser hosts complete the same captured report through a strict token-only request, then download a UTF-8 Blob. No web request accepts a filesystem destination or caller-provided export bytes. The detached symbol-library role cannot operate the project export.

The adapter stages and synchronizes CSV in the destination directory before replacement. Require a regular `.csv` destination, reject symlinks and protect the open project path. The native chooser owns replacement consent. This does not introduce a filesystem lock, permission-preservation policy, parent-directory synchronization or crash recovery guarantee.

## Verification and limits

Regression cases cover actual encoder output, cancellation, replaced/replayed tokens and clients, edits/undo/reopen freshness, native temporary-file output, invalid/failed destinations and unchanged project bytes/history. Browser workflows cover downloaded endpoint values, fixed report-pane bounds and a real intervening Rust edit before completion. Verification also corrected an existing symbol-label regression fixture to select its left pin explicitly instead of assuming random identity order. Recorded gate/platform results belong in the [capability checklist](../implementation-checklist.md#recorded-verification).

This slice exports wire lists only. Terminal/cable CSV encoders remain available headlessly; desktop chooser automation with physical OS input, PDF/print, navigable draft diagnostics and the separate conductor-first W surface remain outside this change. Revisit the single retained export when multiple desktop projects or concurrent export jobs are introduced, retaining explicit runtime ownership and freshness checks.
