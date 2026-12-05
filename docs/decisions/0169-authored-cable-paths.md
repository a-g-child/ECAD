# 0169: Authored cable paths

Status: accepted, 2026-11-30.

A cable depiction has view-local orthogonal geometry on its SymbolCableLink.
Its complete point list runs from the A connector symbol origin to B, preserving
physical A/B identity. Empty points retain the earlier derived direct line contract;
editing a legacy diagonal depiction proposes a local orthogonal elbow. Applying
an edit authors the full path. Projects containing authored points use schema 38;
older headers cannot silently discard them. Invalid, empty or oversized authored
payloads reject. The maximum authored path has 4096 vertices.

Pure ConnectionPath geometry shares wire span, waypoint and collapse rules without
inventing conductor, route or anchor identities for a cable. DrawingRoute adapts
the shared errors back to existing typed wire errors. Cable edits use a closed,
revision-bound application preview and the existing SymbolCableLink command.
The registered path editing action and desktop panel serve both typed targets.
Pointer releases consume the retained proposal; cancellation and invalid previews
cannot modify electrical connections. Cable/core identities and mappings remain
unchanged. Deleting a physical cable remains separate from collapsing its geometry.

Drawing accepts bends through the normal Wire tool. Reusing a cable on another
sheet or from the opposite end preserves physical A/B and existing core mappings.
An already authored depiction retains its path when the same attachment is reused.
Source identity determines point orientation, never coordinate coincidence.

Moving one connector reanchors its local cable leg. A common movement of both ends
translates every vertex; transforming both symbols transforms the complete path.
All calculations and validation occur before mutation. SymbolLayout retains the
exact affected cable depictions alongside symbols, anchors and routes, so undo
restores stored geometry rather than applying inverse movements.

Revisit this contract for trunk/core fan-out or cable-to-explicit-pin drawing.
Those presentations must retain independent conductor terminations and must not
turn a cable trunk into an electrical bus. Direct diagonal path editing and
multi-cable span group editing were outside this initial slice. Decision 0170
adds cable appearance and mixed wire/cable span groups.
