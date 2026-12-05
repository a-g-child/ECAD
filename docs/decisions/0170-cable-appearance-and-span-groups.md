# 0170: Cable appearance and shared span nudging

Status: accepted, 2026-11-30.

Cable depictions use the same stroke properties and geometry controls as wire
routes: drawing colour, width, line pattern, named style, inheritance/reset, exact
vertices and simultaneous selected-span offsets. Drawing colour is separate from
the physical cable/core colour descriptions. Each view owns its cable appearance;
editing a connector symbol cannot change an independently styled cable path.
New depictions copy the route creation preset once. Existing depictions retain
their own appearance when reusing attachments or editing geometry.

The domain property target `CablePath { view, cable }` addresses the exact drawing
owner without inventing a conductor, terminal anchor or route identity. Desktop
selection continues to identify the physical cable; the inspector resolves it to
this typed property target only when the captured view contains that depiction.
Contexts without such a depiction inspect the existing physical cable properties.
Normal property plans/commands retain mixed-selection applicability, exact override
intent, validation and undo. Physical fields delegate to their existing cable owner.
Sparse appearance data requires project schema 39; old headers carrying the field
reject rather than silently dropping intent. Older depictions without appearance payloads remain readable.

Alt-click groups retain separate typed `route_segments` and `cable_segments` maps
inside captured context. Their combined owner set must equal the selection. The
existing path-edit action handles cable-only and mixed groups through one closed
preview, using the same pure ConnectionPath span-offset algorithm as wire routes.
Original span indices and one checked offset apply simultaneously. Pointer snapping
uses the explicitly grabbed typed reference; numeric offsets bypass snapping.
Fixed ends stay attached and appearance/core mappings remain unchanged. A no-op
keeps exact authored intent and history, including legacy derived paths.

All paths validate in a candidate before one command batch commits. Superseded,
invalid and stale previews cannot commit; the dispatcher also checks the exact
captured maps, view, revision and owning selection. Sequence matching includes
both span maps. Whole-object layout/deletion stays disabled for span groups.
Electrical cutting and termination keep their separate wire/core semantics;
nudging a cable never joins or cuts its internal conductors.

This extends decisions 0163 and 0169. Revisit for persistent span identities,
nonorthogonal grouped editing, cable/core fan-out or global routing constraints.
