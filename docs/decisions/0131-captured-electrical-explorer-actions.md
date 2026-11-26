# 0131 — Captured electrical explorer actions

Date: 2026-11-21

Status: accepted

## Decision

Deliver UI3.1 as a bounded explorer slice before expanding canvas counterparts
or ambiguous/mixed picking. Right-click, Context Menu key and Shift+F10 open one
object's action popup. Opening visibly selects that object alone; it is not a
mixed-selection operation. Properties is common. Device/terminal/symbol entries
expose existing device part/connection-label reviews; cable entries expose its
core/part reviews; conductor/route entries expose endpoint and numbering reviews;
routes and symbols expose their existing drawing/definition editors.

Use the existing menu presentation, registry availability/effective shortcuts,
shared tooltip projection and central dispatcher. Do not invent action IDs,
expose unimplemented Make local behavior, or infer a cable for an unbundled
conductor. Available actions still perform their existing core validation.

Capture a deep copy of the exact target/context only after selection/navigation
accepts it. Reject a changed revision or a superseded opening attempt; never
silently rebase a delayed opening. Existing dispatch/core validation rejects
stale captured actions. Keep pending fields, composition, active tools, gestures
and other editors protected. For this slice, unfinished property fields block
opening with an explanation rather than being implicitly completed by a context
menu request. Target-specific review opening then retains its existing closed
proposal, ownership and undo rules.

Escape/cancellation returns focus by stable explorer identity. Choosing a command
lets the destination review own focus; an asynchronous menu close must not steal
it. Native modal input isolation and local arrow/Home/End navigation preserve
protected Enter/Space repeats and IME. Opening/selecting a menu is not a document
command or undo step.

## Verification and follow-up

Isolated controller tests cover captured identity/revision, changed revisions
during async selection, rejected selections, unfinished work and cancellation/
command focus handoff. Browser workflows cover actual part/numbering target
preselection and unfinished-field/keyboard behavior. Record executed versus
unavailable checks in the capability checklist.

The [integrated tasklist](../ui-integration-plan.md#integrated-workflow-tasklist--2026-11-21)
owns canvas counterparts, linked picking, tool guidance, object search, tracing,
repeat placement, navigation and explicit ownership follow-through. Do not treat
this popup as completion of UI3 or a substitute for Make local integration.
