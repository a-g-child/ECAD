# 0160: Direct movement of complete selected assemblies

Status: implemented; verification is recorded in the implementation checklist.

## Decision

An enclosure selection can include symbols, their owned pin anchors and the wires
between them. Dragging a selected body, pin or wire moves that complete assembly
in one closed movement proposal and one undo operation. Keep the existing direct
release-to-commit gesture, captured revision, snapping exclusions and cancellation.

The shared layout validator accepts an explicitly selected route only when both
of its attached anchors are carried by selected anchors or complete selected symbol
representations. Such routes are redundant selection members: their anchors own
layout, and the route is processed once through the existing affected-route union.
Never assign them independent layout origins or apply an offset twice. Missing,
partially carried and free-ended route selections still reject coherently; selecting
an owned pin without its symbol remains unsupported.

A selected owned pin or fully carried route can be the explicit grabbed movement
reference despite being deduplicated from layout origins. Use the real pin position
or the route's first retained vertex as its exact reference coordinate. Require that
reference to remain in the captured selection. The pointer's grabbed offset is
preserved. Menu and tool availability continue using core validation, and single-wire
section/continuation dragging keeps its existing behavior.

No geometry algorithm, electrical connectivity, history format or persistence schema
changes. Existing localized translation preserves every internal route vertex and
exact undo restores the stored layout. Revisit whole-wire movement separately when
free-ended routes need an explicit group ownership policy.
