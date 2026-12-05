# 0172. Single-contact cable overviews

Accepted 2026-12-01.

An ordinary published symbol with one pin supports wire and cable drawing. The
tool chooses the meaning of a click. An overview cable attaches to the exact
placed pin position. It creates an empty assembly. Its drawing carries no
pin-count assumption or implicit conductor. Existing explicit connector-group
drawings retain the reference matching described in decision 0167.

A representation can name a detailed device occurrence by stable identity.
Its original terminal remains available for a wire or a reverse conversion.
Assignment changes the live drawing caption. A new empty overview assembly can
follow the assignment at either end. Existing wiring, construction, pinned
bodies and shared depictions retain their physical data. Diagnostics compare
the claimed ends with actual cable endpoints and detailed conductors. Contact
numbers may differ across the cable, and unassigned ends or incomplete wiring
can be saved.

Converting a wire moves its actual conductor into the new cable and transfers
its route geometry and appearance to the depiction. Converting back uses that
conductor or creates a conductor for an empty cable. Removing an assembly with
additional dependencies requires a separate electrical edit. Commands capture
exact inverses. Schema 41 persists single-contact overview intent and detailed
assignments while retaining older field-free encodings.

Revisit for floating cable ends, assignment to individual ports on multi-port
equipment, or fan-out of a multi-core cable into several detailed routes.
