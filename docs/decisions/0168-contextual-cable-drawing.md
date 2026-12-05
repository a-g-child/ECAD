# 0168: Contextual cable drawing

Status: accepted, 2026-11-30.

The normal Wire tool accepts typed cable attachment targets as well as real
terminal pins. Clicking two collapsed connector symbols creates or depicts a cable;
clicking individual pins retains the existing wire workflow. A cable attachment
is never converted into a terminal, junction or common electrical node. The Line
artwork tool retains its graphical-only meaning.

Source/destination intent, target halos, preview queues, cancellation, original
revisions and monotonic commit inputs use the established wire tool. The Rust
preview retains fresh cable/core identities and a closed ConnectorPreview. Hover
and cancellation do not mutate the project. Every update invalidates the prior
proposal, including failed updates or a cursor moved away from a valid target.
Commit consumes the exact retained transaction through the existing connector
registry action and application command batch. It does not resolve targets again.

Cable references match automatically on creation. Depicting an already attached
pair retains the physical cable, its A/B identity and custom core terminations.
Decision 0169 extends overview strokes with authored orthogonal paths and accepted
bends. Empty clicks add geometry without creating floating electrical cable ends. Equipment ports and
standalone connectors use the same typed targeting. Explicit hits take precedence;
nearby port candidates are view-scoped, tolerance-bounded and deterministic. A
real terminal hit keeps terminal intent rather than being silently changed to a
nearby cable port.

Cable-to-individual-pin or cable-to-detailed-symbol targets currently explain that
fan-out needs explicit core-to-pin wiring. They do not commit a partial wire or
manufacture a bus. A future fan-out presentation should show one cable trunk and
separate routes for its existing core identities, ending on the detailed symbol's
real terminals. Each branch must preserve its own termination and unused/unresolved
state. Reference matching may supply a default; custom correspondence must remain
explicit. Trunk/branch geometry must never short the cores together or duplicate
the physical cable. Revisit the view-local geometry contract when implementing
those branches.
