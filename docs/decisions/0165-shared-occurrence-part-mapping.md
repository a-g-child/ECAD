# 0165: Shared visual mapping for device part assignments

Status: accepted, 2026-11-29.

The mapper presentation and unknown-data acknowledgement policy are superseded by [ADR 0166](0166-reference-only-part-assignment.md). Historical validation and ownership contracts remain applicable.

The sheet's manufacturer-part review and both library entry points use one
`ConnectionMappingGraph` control. Click, keyboard activation or drag pairs the
left endpoint with a right endpoint. Library mappings retain symbol-pin and
catalogue-connection identities; occurrence mappings adapt the control to actual
device-terminal and checked part-contact identities. Selecting a contact already
linked to another real terminal moves that contact; linking a terminal already
in use clears its previous contact choice. These are pending form edits.

The occurrence review shows the captured symbol body and its explicit pin-to-real-
terminal bindings, all real terminals including those absent from a simplified
symbol, and available catalogue reference pictures. A selected representation
wins over another representation in the active view or another view. Engineering
labels are display text; geometry, printed numbers and row order never determine
identity or connectivity. Devices without a symbol retain the same terminal list.

Independent device requirements and source declarations sit in expandable
sections. New local declarations open their editor; retained unfinished drafts
open their requirement fields. Explicit spare and unmapped choices remain in
Contact assignments and spares. Catalogue connections without checked contacts
are read-only references, and assignments still require explicit acceptance of
unknowns. Viewing references never manufactures electrical capabilities.

No project persistence or committed edit contract changes. Projections and
pictures belong to the captured review, not authoritative document data. The
existing ordered draft queue, closed preview, original revision, IME protection,
pinned ownership checks, lifecycle guards and one undoable application batch
remain responsible for edits. Library publication and recommendations retain
their separate lifecycle; existing symbols, terminals and routes are preserved.

Verification covers real Rust-backed click/keyboard/drag/reassignment, explicit
spares, incompatible and unknown declarations, exact history/save, unfinished
field recovery, both library entry points, read-only informational references,
partial symbols with extra real terminals, and dark/narrow dialog layout.
