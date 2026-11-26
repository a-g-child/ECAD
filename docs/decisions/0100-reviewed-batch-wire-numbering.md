# 0100 Reviewed batch wire numbering

Date: 2026-11-18

Status: implemented; current verification is recorded in the capability checklist.

## Captured selection and numbering modes

The registered **Number wires** operation captures one project/session revision and an explicit selection of real conductors. Select them in the Electrical explorer, using Shift for multiple selection. Routes, cables, terminals and mixed selections are not implicitly expanded or converted. Targets deduplicate and sort by conductor ID, independently of drawing layout or physical core marking.

The default mode fills only unnumbered selected conductors. Existing selected numbers remain reserved and do not consume sequence values. **Replace existing numbers** explicitly numbers every selected conductor. The dialog shows each actual conductor ID, its original number or Unnumbered, and the exact proposed result. Preserved values, actual changes and already-matching values have separate labels. Editing a parameter disables Apply until a fresh Preview succeeds.

Prefix and suffix are literal text, with no expression language. Start/step are positive u64 integers; minimum digits is 1–20. Generation pads decimal digits without truncation and advances only when another eligible conductor needs a value. One conductor can receive the maximum u64 value without an unnecessary final increment. Overflow and invalid resulting labels reject the whole proposal; collisions never skip sequence values. Empty, signed, fractional, exponential or overflowing integer input rejects before planning. Transport uses exact strings, including values beyond JavaScript's safe integer range.

## Final map validation and localized history

`preview_wire_numbering` creates the complete original selection, review rows and changed-value map once. A temporary project validates the map against all real project conductors, including unselected objects, pinned occurrences and preserved selected numbers. The sample pattern is validated even when fill mode has no eligible targets.

`Project::replace_wire_numbers` validates and replaces addressed occurrence parameters simultaneously, returning their exact prior optional values. Its final-map check allows selected numbers to swap without temporary duplicate values. Missing targets, invalid text and final collisions leave the original map untouched. A single application command retains only the affected old values for undo; it does not record a whole project snapshot. No-op proposals preserve revision, checkpoint and redo. Transaction rollback and undo/redo restore exact assignments, including absence and swaps.

The dispatcher verifies the original revision and complete selected conductor set before committing the retained command. It never regenerates values, rereads current selection as replacement targets, renames a physical core mark or changes wiring/routes. Project numbers remain editable occurrence parameters on pinned conductors; source bodies, revision bindings and physical attributes remain unchanged. Numbers are stored values and do not renumber automatically after unrelated edits or deletion/insertion.

## Review protocol and lifecycle

The strict bridge protocol retains an opaque review ID, monotonic preview serial and one closed proposal. A matching Preview invalidates the previous token before parsing options, including malformed, unknown and invalid fields. An old or foreign review cannot invalidate the current one. Commit accepts only its latest token and uses the shared registry/dispatcher/input stream. Failed and cancelled requests consume their delivered input IDs as usual; replay cannot apply a batch.

Review entry rechecks actual conductor eligibility through the shared captured action query. Menu/palette/keyboard use the same registered action; it starts unbound and ignores native repeats. A pending review locks conflicting tools, field edits, save-as and editor/lifecycle replacement. Native dirty/revision keys include the review and preview serial even before document edits. Cancel and shared placement cancellation preserve the document/history. A new review starts with new capture/default inputs, not a rebased old proposal.

The frontend renders core review rows and retains exact input strings. Text/IME input does not invoke numbering actions or cancel an active composition. Preview/Apply/Cancel are protected during composition or asynchronous work. Delayed replies must match the still-active review before changing its UI. Invalid input remains editable for correction, and cancellation releases the review without creating an undo entry.

## Storage and remaining work

Batch numbering uses the existing project occurrence-number records and existing report formats; there is no schema bump, persistent numbering policy, library write or new engineering field. Offline save/reopen retains the accepted values. Pinned physical bodies continue to use their chosen revisions. Planning currently clones a temporary project and validates the complete numbering map; this is not a measured locality or scale guarantee.

The [roadmap](../roadmap.md) retains R3's remaining topology decisions: junction, splice, shield, pair and bridge semantics. Hierarchical naming scopes, arbitrary numbering expressions, net/circuit identifiers, end sleeve text and automatic continuous numbering require separate contracts rather than changing the meaning of these conductor labels.
