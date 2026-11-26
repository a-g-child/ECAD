# 0136 — Additive picking and whole-selection context menus

Date: 2026-11-21

Status: accepted

## Decision

Extend the existing Select other picker with an explicit Add to selection checkbox
and Shift-click / Shift+Enter activation. Ordinary activation still replaces
selection. Add forms a stable identity union, so choosing an already selected
object keeps it selected rather than applying the ordinary Shift-click toggle.
The label shows the captured group's size and uses the existing theme accent.
Changing mode, previewing and cancelling do not themselves change selection.

Capture the original group before opening an object menu, and separately capture
the expected current selection when preparing the registered picker request.
Right-clicking an unselected object retains ordinary single-object preselection;
Add can restore the original group plus the explicit candidate. Cancelling the
picker keeps the context menu's preselection, as before. Right-clicking an already
selected member now preserves the entire group, including in the electrical
explorer. Source selection changes invalidate delayed/open picker proposals even
when the document revision is unchanged. Closed/replaced popup callbacks cannot
activate another choice.

The sheet selection owner accepts a closed candidate/baseline/context, validates
same-view drawing targets and retained baseline identities, and issues a read-only
inspect request at the original revision before changing local selection. Recheck
the captured context, pending/locked state and selection request sequence after
that await. Never complete unfinished fields, open a different sheet, rebase the
proposal, toggle a selected identity off or overwrite a newer selection. Reuse
canonical selection deduplication; no document command, history entry or persistent
preference is introduced.

Canvas group menus offer whole-group Properties, Move/Rotate/Mirror and drawing-only
Delete, plus the existing overlap picker. Explorer group menus offer whole-group
Properties. Single-object electrical reviews, symbol editing and exact single-object
navigation are omitted rather than silently targeting one member. Core action
availability remains authoritative; layout action queries now provide captured
booleans/reasons and the host retains its supported-target checks. Unsupported
physical/drawing mixtures explain their unavailability. The existing canvas keyboard
menu supports groups; overlap picking still requires an explicit fresh pointer
location when there is no unique selected keyboard anchor.

## Verification and limits

Isolated tests cover union/idempotence, pre-menu baseline restoration, replacement,
checkbox/modifier activation, composition/repeats, cancelled/closed callbacks,
changed targets/views/revisions, pending input and delayed backend validation.
Menu tests cover captured group dispatch, cancellation, unselected-target behavior
and mixed electrical Properties. A real bridge test checks whole-selection layout
availability and read-only contextual queries. The browser workflow adds a second
object, opens group Properties, and deletes/undoes both drawings as one existing
command; execution remains subject to the documented sandbox restriction.

Inventory stays 133. No model mutator, storage schema, source ownership rule or
workspace layout changes. Broader electrical bulk-review actions, object search,
active-tool guidance and native/browser interaction acceptance remain explicit
follow-ups in the integrated tasklist.
