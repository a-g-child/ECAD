# 0135 — Keyboard starting points for overlap picking

Date: 2026-11-21

Status: accepted

## Decision

Extend the existing Select other action and picker rather than installing a new
shortcut listener or independent selector. Canvas pointer context menus keep the
clicked point. Keyboard context menus use their one selected drawing object.
View and command search prefer one selected representation in the current view;
without one, they can use a fresh canvas pointer location. No arbitrary member
of a mixed/multiple selection is chosen as a keyboard anchor.

Find a visible sample point on that representation using rendered SVG geometry
and its screen transform. Sample at most 24 primitive strokes at five fractions,
then nine text/image/group bounds points. Deduplicate points and verify every
eligible point against the actual SVG hit stack: the original selected identity
must be present and no foreground UI panel may cover it. Prefer the first point
with the most distinct same-view drawing hits. Bounds alone do not establish
an overlap, and geometry coincidence does not establish electrical connectivity.
This is bounded representative-point picking, not an exhaustive intersection
search. Use the pointer to choose another specific part of a large object.

Do not pan, fit, alter selection or expand the explorer while finding a point.
If the selected object has no exposed eligible sample, explain how to select a
visible object or point at an overlap. Do not fall back to an old cursor point
for that selected object. Pointer fallback expires after project revision, view,
sheet, camera or canvas viewport changes. Pending fields, tools, composition and
modal surfaces keep their existing guards, including the initial unloaded state.

Capture candidates before the registered action request. Keyboard proposals also
retain their original selected identity; changing selection invalidates delayed
replies or an open picker even when the document revision is unchanged. Existing
revision/view/sheet/camera guards, explicit candidate preview/choice and Cancel/
Escape behavior remain. No candidate hit query runs after the core reply.

The synthetic event from the existing keyboard canvas-menu handler has no DOM
target; actual pointer context-menu events have one. This distinction selects the
starting-point policy without adding another global input-delivery path. The
registry description now explains both starting points; inventory remains 133.
Persistence, committed model commands, authored appearance and layout are unchanged.

## Verification and limits

Isolated regressions cover keyboard use without pointer history, transformed bent
strokes with empty bounding centres, best-point hit order, bounds-only rejection,
foreground panels, offscreen objects, bounded sampling, unavailable geometry,
expired pointer positions and changed selected anchors. Existing picker/navigation,
IME/repeat, theme, focus and cancellation cases remain in the gate.

The real-state overlap workflow now includes Shift+F10 and command search after
Fit expires the old pointer location. Browser execution and native visual/keyboard
interaction still require a host allowed to launch the loopback harness. Additive
picking, mixed context actions, object search and broader tool guidance remain
separate slices of the integrated tasklist.
