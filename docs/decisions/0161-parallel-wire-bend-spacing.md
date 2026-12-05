# 0161: Parallel-wire bend spacing during device movement

Status: implemented; verification is recorded in the implementation checklist.

## Decision

Coordinate the affected route union after ordinary local endpoint adjustment and
before atomic route-layout validation. When one end of a parallel connector bank
moves, simple orthogonal bank-to-bank routes must retain distinct bend channels,
using the smallest existing pin pitch as their minimum centreline clearance.
Electrical conductors, ordered A/B attachments, pin mappings and appearance remain
unchanged. This is drawing geometry, independent of physical cable routing/length.

Recognise horizontal and vertical banks from their actual attached endpoint
positions, same view, matching pin order/offset and common movement vector. Consider
only routes with one stationary end and one moved end and a straight or simple
u-v-u corridor. Build crowded components using exact axis-aligned segment distances;
include near approaches below the existing pitch, not just coincident segments.
Distant independent wires do not enlarge a local fan. An existing fan with a turn
on a connector boundary is also repaired; include neighbouring components if adding
the escape would otherwise crowd their lanes. Coincident/shared terminal
positions do not imply independent channels or new connectivity.

Allocate each component's channels from its fixed bank toward the moved bank.
Spatial pin order, not labels or route IDs, determines the offsets. For a downward
move of a horizontal bank, the top wire receives the longest horizontal stub,
the middle a shorter stub and the bottom the shortest stub. All generated fans
retain a 5 mm straight exit at the fixed connector and at least 5 mm of straight
approach at the moved connector before the nearest bend. Reverse the ordering
for an upward move; transpose the policy for vertical banks. Nonuniform source
spacing supplies exact offsets. Keep authored channels that already meet that clearance and the
normal endpoint policy for free paths and more complex detours.

The same preparation recovers simple previously collapsed paths when their bank is
moved again. It does not add a persistent routing constraint or perform global
obstacle avoidance. Require enough longitudinal room for the component plus both straight connector exits and reject
remaining same-bank conflicts rather than silently committing a crowded path.
Use checked integer micrometres with wider intermediate arithmetic; squared-distance
comparisons avoid both floating point and overflowing sums.

Both-end common-offset movement still translates every retained vertex exactly.
Undo/rollback restore exact stored layouts, including a formerly overlapping layout;
no inverse routing calculation is used. Closed previews keep the original revision
and commit their reviewed geometry. No schema, action ID, keyboard listener,
electrical topology or library publication changes are introduced.

## Revisit

Arbitrary obstacles, complex authored paths, changed pin order, free-ended wires,
branch/junction fan-outs, configurable clearance and device-side escape-direction
constraints require an explicit broader routing policy. The local pairwise work is
bounded by the affected bank; no large-bank or interactive capacity claim is made.
