# 0167: Connector symbols and shared cable views

Status: accepted, 2026-11-30.

Connector presentations belong to the normal symbol library. A cable-connector
symbol has artwork, zero individual pins, a cable attachment at its origin and a
1–256 contact creation default. A detailed symbol has ordinary terminal pins.
The attachment is a typed connector reference, never a substitute terminal or a
conductive bus. Its default count seeds a new standalone occurrence; another
representation resolves the existing connector's actual contact inventory.

A real connector is a named device-local group of existing terminal identities,
with unique local printed references. Equipment ports can group a detailed
symbol's mapped terminals without introducing equipment or BOM rows. A standalone
connector covers its owning device's terminals. Groups are disjoint. Stable local
connector identities remain scoped by their actual device when reusable electrical
bodies materialize; contact IDs remap with the device's terminal IDs.

Cables retain ordered A/B ends and actual member conductors. Optional connector
references narrow the existing device/subsystem endpoints. One cable end can
occupy a connector. Core terminations and screen bonds remain on actual terminals;
external wiring and explicitly unused contacts cannot contradict one another.
Unmarked, unconnected contacts remain unresolved. Ordinary terminal wiring never
accepts the collapsed attachment as an electrical endpoint.

New cable creation defaults to unique exact local reference matching. Core marks
come from the union of connector references; unmatched or unused ends remain
unresolved. Choosing **Define on a detailed sheet** creates the same physical cores
with unresolved ends, editable through the established termination/wiring tools.
Reopening a cable or depicting it on another sheet never reruns matching. A reverse
selection preserves the cable's original A/B identities. No protocol wiring is
inferred from an Ethernet name or an MFP description.

A view-local cable depiction connects two existing collapsed symbol occurrences.
Its initial straight stroke follows their origins and has no independent authored
bend geometry. Removing that depiction or a symbol from the drawing preserves
physical cable/core identities. Physical deletion removes dependent depictions;
localized inverses restore exact references and content. Contact-level views use
normal detailed symbols of the same device/group and the existing real conductors.

Simple connector MFP assignment is selection-only. Library profiles store an exact
symbol/MFP pair and no pin links; occurrence assignments retain Unverified status
and do not claim physical spares or create terminals. Equipment-port MFP references
are separate from the owning equipment's procurement selection. Detailed pin maps
remain in detailed symbols. Pinout/connection-label library integration and mating
relations remain later work.

Persistence versions are project 37, symbol body 6/symbol library 5, electrical
reusable body 11/subsystem library 9, and MFP library 6 for selection-only profiles.
Older field-free content retains its canonical envelope. New fields under older
headers reject. Application commands validate closed proposals against captured
revisions and preserve source ownership and exact undo.

Revisit for multi-connector artwork within one symbol, branching attachments,
reusable pinout adoption, explicit spare-core end declarations, or authored
multi-segment cable strokes. Do not add these responsibilities to the simple MFP
picker.
