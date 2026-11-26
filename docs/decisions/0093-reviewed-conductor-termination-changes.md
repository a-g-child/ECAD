# 0093 — Reviewed conductor termination changes

Date: 2026-11-18

Status: implemented; verification is recorded in the capability checklist.

## Electrical intent and drawing resolution

Edit → Review wire endpoints and the shared command registry expose an explicit electrical operation for one selected conductor or its drawing route. Choose end A or B and an actual terminal identity, or deliberately disconnect it. A/B is stable identity, not signal direction. Conductor identity, cable membership, devices, terminals and anchor placements remain unchanged.

The review enumerates every route of that conductor, including hidden/unplaced views and views shown on multiple sheets. It requires exactly one disposition per route. Reconnect requires an existing same-view anchor for the chosen terminal or explicit removal of the route from that view. It does not silently choose even a sole new anchor. Disconnect offers exact geometry retained with a free end, or explicit route removal. Missing target placements do not invent anchors or devices. Other routes and conductors are unaffected.

An explicitly rebound endpoint uses the existing deterministic local endpoint-leg rule, retaining the rest of the path and its orthogonal/free policy. Disconnect retains every point exactly. Invalid/collapsed geometry rejects with no partial edit; removal remains an explicit resolution. Geometric coincidence, crossings, labels and identical displayed terminal numbers never infer connectivity.

## Atomic command and validation boundary

The application requires a complete route-ID map, then prepares route removals, the existing validated `SetTermination`, and exact retained-route insertions as one closed candidate. This ordering satisfies continuity guards at every intermediate command. Only the final whole-project-validated proposal reaches Apply. Session revision and selected conductor are rechecked by the shared action dispatcher; commit never re-queries anchors or reconstructs geometry.

The existing electrical setter retains pinned-instance ownership, hierarchy/interface and cable/core constraints. A failed preview changes neither the session nor history; a failed commit uses existing transaction rollback. Make local remains an explicit separate command retaining historical ancestry. Undo/redo restores exact electrical attachments, route membership/identity, geometry and appearance in one step. An identical candidate yields no commands and preserves redo. A removed selected route falls back to inspecting its real conductor.

## Captured review and host lifecycle

The bridge retains the original context and an opaque review identity. Every preview invalidates the previous token before parsing; failed/incomplete/duplicate/foreign maps cannot reuse an older valid proposal. Commit consumes only the current retained proposal. Explicit cancellation must match the current review and shares the host monotonic input stream. Failed commits retain the review and require a fresh proposal.

Retained reviews count as dirty for native close/quit and participate in the lifecycle key, including failed previews. Direct requests, unrelated actions, editor switches and file operations cannot bypass the retained review. The dialog offers before/proposed route geometry for every view and a summary of endpoint and route removals before Apply. Cancel preserves project, save checkpoint, history and redo.

The new request family lives in a typed nested transport module. The existing central bridge request/response envelope remains above the file-size guideline; this slice reviewed the exception from ADR 0091 and keeps new behavior/DTOs outside that envelope. Reconsider splitting the central envelope when adding another host protocol family. No persistence version or new dependency is required.

## Remaining R3 work

Cable/core assignment UI and physical wire fields remain separate. Junction/splice/shield/pair/bridge semantics still require decisions before authoring them. This review changes one real endpoint at a time; it does not implement bulk swaps, automatic placement, obstacle routing, route deletion by endpoint dragging or automatic cable reassignment.
