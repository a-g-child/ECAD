# 0132 — Canvas context and exact object navigation

Date: 2026-11-21

Status: accepted

Follow-up: [ADR 0134](0134-physical-object-drawing-destinations.md) extends this
first slice with explicit physical-object destinations and ambiguous sheet choices.

## Decision

Use one captured object menu for the electrical explorer and sheet canvas. Keep
one explicitly selected target for this slice; opening a menu is not an edit.
Canvas entries reuse applicable electrical reviews and drawing-only operations.
Removing a symbol representation does not remove its equipment. Cancellation
returns focus to the originating surface; command handoff leaves focus to its
destination. Preserve the existing Symbol menu label while sharing its behavior.
Blank-canvas sheet settings and definition-editor tools retain their owners.

Register Find in explorer and Locate on drawing centrally as unbound, read-only
project actions. They appear in context menus, View and command search, sharing
registry state, captured revision and monotonic delivery. Both require exactly
one existing target and reject active tools, stale contexts and replayed inputs.
Definition-editor contexts are unavailable for these project-object actions.

Find in explorer accepts any existing project object. The host reveals the exact
row, opens only its ancestors, restores the explorer if collapsed and focuses
that row without moving the drawing camera. Locate on drawing accepts only an
actual drawing representation with an attached sheet. Prefer a captured matching
sheet; without one, require a unique attached sheet. Do not guess a drawing copy
for a device, terminal, conductor or cable, or select an arbitrary sheet when
several display the same view. Broader physical-object destinations need an
explicit chooser in a later slice.

The application resolves the sheet. An additive bridge DTO carries the exact
revision/target and optional sheet using strings, independently of scene floats
and persistence. Navigation effects wait until the originating action releases
its busy state, then reuse normal sheet activation/diagnostic navigation guards.
No busy-lock bypass, synthetic object identity or document command is introduced.
The host revalidates the revision after delayed sheet activation.

Contextual action queries also carry registry-disabled reasons alongside their
existing booleans, so menus explain exact target eligibility rather than reusing
an empty-selection snapshot reason. Old late query responses remain rejected by
the captured query key. Workspace/editor/navigation registrations move into their
own cohesive module; existing defaults and bindings stay intact. Inventory: 132.

## Verification and boundaries

Bridge regressions cover read-only exact responses, preferred/ambiguous sheets,
physical-object rejection, mixed selection, stale/replayed inputs, active tools
and contextual reasons. Existing registry/router tests protect the metadata
extraction. Frontend controller cases cover source-specific focus/capture.
Real-state browser workflows cover drawing → explorer → drawing, keyboard menus
and unavailable physical destinations; record actual execution separately.

This advances UI3.1 and the exact-identity portion of UI3.2. Mixed context actions,
transient hover cross-highlighting, physical representation choice, Select other
and electrical tracing remain separate tracked work. No storage schema changes,
rewiring, publication or project-history entries result from navigation.
