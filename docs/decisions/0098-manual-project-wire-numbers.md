# 0098 Manual project wire numbers

Date: 2026-11-18

Status: implemented; verification is recorded in the capability checklist.

## Model and editing

Implement the manual-numbering part of [ADR 0097](0097-electrical-field-ownership-and-wire-numbering.md). The project owns a typed conductor-ID-to-number map. `Conductor` bodies, terminations and reusable source comparisons remain unchanged. Present numbers are exact case-sensitive text, unique across real project conductors. Values have 1–128 Unicode scalar values, no control characters and no surrounding whitespace. Absence is explicit and distinct from a blank string or mixed selection.

The property registry exposes `wire_number` as optional text on real conductors. The existing electrical explorer and inspector provide a single-line input: Enter/Tab completes captured pending fields and Escape reverts them. Empty editor input means explicit absence. Ordinary property planning skips only inapplicable objects and rejects duplicates, invalid values, missing targets and stale contexts atomically. Selecting a graphical route does not change field ownership or secretly edit the underlying conductor.

This occurrence parameter is editable on pinned conductors. Other source-derived fields retain their existing restrictions. Placement starts unnumbered, Make local and ancestry changes preserve numbers, and publication bodies reject project wire numbers rather than silently discarding them. A caller constructing a publishable body must explicitly exclude project parameters.

## Exact lifecycle history

Removing a conductor clears its number; the inverse retains both the exact conductor and number. Compatible revision adoption retains numbers by surviving placed identity and clears removed conductor parameters. The localized inverse captures the previous occurrence's number map in addition to its binding. Undo, redo and transaction rollback restore removed parameters as well as electrical content. Restore operations validate a temporary candidate before replacing the project, so a failure cannot leave partially restored content.

The authoritative map uses deterministic conductor-ID order. A single edit scans present values for uniqueness; full validation checks references, text and uniqueness. No second persistent store or derived index is introduced. Revisit indexing after measured numbering workloads justify it. Adoption/restoration currently constructs whole-project candidates; this slice makes no locality or performance guarantee.

## Storage and reports

Project schema v21 adds optional `wire_numbers` records with exact conductor IDs and text. Readers reject duplicate entries, duplicate values, invalid/dangling references, unknown fields and use of this field under older schema versions. Legacy projects load unnumbered. Projects with no numbers continue to select their prior canonical envelope according to their other capabilities; clearing the final number does not force v21. Reusable source/library schemas stay unchanged.

Connection reports capture the optional number separately from conductor ID. The live connection table adds a Wire number column. Existing fixed-header CSV encoders retain their bytes. Explicit extended encoders append `wire_number` to wire, terminal and cable outputs, with blank values for unnumbered conductors, empty cables and unconnected terminals. Identity order, quoting, historical versus current observations and freshness checks remain unchanged.

Reports offers the separately registered **Export wire list CSV with wire numbers** action alongside the original export. Its captured report retains the selected format through browser download and native chooser completion. The host queries the retained token for the suggested filename, rejecting stale or replaced work before opening the chooser. Completion revalidates freshness, client and monotonic input as before. Native write failures and cancellation do not alter project data or history.

## Remaining work

Physical colour/area, cable core marks, type libraries and reviewed batch numbering remain unimplemented under the [field contract](../electrical-fields-and-numbering.md). Junction/splice/shield/pair/bridge semantics remain separate decisions. Manual numbers provide no automatic numbering, net identity, end sleeve formatting, conductor sizing or electrical analysis.
