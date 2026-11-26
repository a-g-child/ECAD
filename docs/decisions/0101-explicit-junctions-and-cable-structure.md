# 0101 Explicit junctions and cable structure

Date: 2026-11-18

Status: accepted design; not implemented.

## Context

The current model preserves two-ended physical conductors, device-owned terminals, cable A/B ownership, pinned electrical bodies and exact all-view undo. Adding graphical branching or treating labels as nets would lose physical wire identities, numbering ownership and report multiplicity. Pairs, conductive screens and installed terminal bridges also have different electrical meanings.

## Decision

Adopt the [electrical topology contract](../electrical-topology.md). Represent a junction or splice as a classified device with real terminals, initially one common terminal. Different terminals connect only through explicit identified internal links or installed terminal bridges. Preserve ordinary two-ended conductors and derive revision-bound continuity without introducing persistent net IDs.

Cable pairs group exactly two real cores without connecting them. Screens have explicit core coverage, continuous A/B screen ports and explicit terminal bonds. Drain wires remain ordinary conductors. Wire hops remain presentation of unconnected crossings. References, source ownership, reviewed compound changes and extended reporting must be validated together.

Start implementation with explicit fixed internal links and headless continuity observations, including command history, ownership, persistence and report coverage. Junction/splice authoring, terminal bridges and cable structure follow through the single roadmap. Mid-route conductor splitting, cross-boundary bridges, screen sections, automatic grounding and simulation are outside this initial contract.

## Consequences and revisit conditions

Existing devices are not implicitly shorted and old documents retain their meaning. Generic junctions do not assert purchased parts; physical counts and conductor numbers remain stable. New model behavior needs typed identities and versioned project/reusable-body storage, but this design-only change bumps no schema and changes no runtime behavior.

The device/terminal representation avoids a second endpoint system for branching, at the cost of explicit classification and placement tools. Revisit it if real multi-contact splice or terminal-capacity workflows cannot express their connection groups clearly. Extend cable ownership before supporting mid-span splices or shield taps; do not bypass existing A/B validation. Persistent net identities, switched contacts, ratings and manufacturer compatibility require separate decisions supported by concrete workflows.
