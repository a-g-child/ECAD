# 0137 — Guidance for text and symbol placement

Date: 2026-11-21

Status: accepted

## Decision

Start active-tool guidance with the shared sheet text/symbol placement owner.
Keep its existing non-modal canvas panel, retained input nodes, real preview queue,
original session/token, dispatcher and commit/cancel lifecycle. A presentation-only
component supplies content/position stages, next-step instructions, local preview
errors, snap feedback and the shared action footer. It does not infer readiness,
create identities, query targets or perform model operations.

Put the fields and preview guidance in an internally scrolling body. The existing
title and actual Apply/Cancel buttons remain outside that body, inside the bounded
panel. Do not clone actions or move them into a second dialog. Buttons retain
existing safety: Apply waits for a valid latest preview and Cancel is disabled
while initialization/commit is in flight. Label disabled Apply with its reason.
Exact position uses native details/summary disclosure, initially expanded to keep
existing numeric workflows. Its open state lasts with the current tool owner only;
no persistent panel preference is written.

Use a polite live region for meaningful stage changes and an alert for the current
preview error. Associate instructions/errors with the retained fields. Ordinary
pointer previews update a separate non-live feedback line, keeping the live stage
stable. Deduplicate repeated preview status messages and repeated error DOM text;
do not clear/re-announce an identical error on every invalid pointer position.
Actual field edits clear their old local error, and a validated preview clears it.
Keep exact user input while a preview fails; stale replies cannot restore errors
or enable Apply. Existing lifecycle failures during begin/commit still follow the
existing global status/cleanup path, rather than displaying a live panel for a
possibly consumed core tool.

Plain Enter remains a newline in text; Ctrl/Cmd+Enter applies, numeric Enter applies,
and Escape cancels. Composition, read-only existing-device designations, snapping,
Alt suppression, candidate cycling and serial preview draining stay with the current
owner. Commit still uses the bridge's latest closed token; no new geometry or model
validation is delegated to the panel.

## Verification and remaining scope

Isolated tests use the real placement controller, preview queue, text content editor
and presentation component with a bounded transport/DOM fixture. They cover stages,
retained controls, numeric disclosure, local errors/input preservation, invalid
preview token rejection, latest-preview draining, suppressed stale errors/cancelled
replies, non-repeated pointer announcements and existing-device symbol placement.
A real-state browser case checks local error recovery, disclosure, a resized/scrolling
text field, footer visibility, stable canvas bounds and cancelled model state.

This delivers UI3.3a for text/symbol placement only. Movement, layout, path, primitive,
wire and route editing guidance remain with their existing controls until their
own bounded integration slices. Repositioning, remembered panel placement, dragging
and repeat-placement policy remain future work; do not infer those preferences from
this component. Registry inventory stays 133; persistence, ownership, authored
geometry, units and committed command semantics do not change.
