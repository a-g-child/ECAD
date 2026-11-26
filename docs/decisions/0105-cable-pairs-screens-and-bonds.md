# 0105 Cable pairs, continuous screens and explicit bonds

Date: 2026-11-19

Status: implemented through the headless core and bounded desktop cable review; actual checks and platform limits belong in the [capability checklist](../implementation-checklist.md#recorded-verification).

## Source-owned construction and complete identities

A Cable contains immutable construction values: unordered pairs of exactly two distinct member cores, screens covering nonempty explicit sets of member cores, and identified bonds from a screen's A/B port to a real terminal. PairId, ShieldId and ScreenBondId are cable-local typed identities; complete project identities include the owning CableId. A screen port is (CableId, ShieldId, End). This follows the existing device-local internal-link convention rather than adding redundant global instance maps. Placement remaps the cable, all core references and every bond terminal; surviving local structure IDs remain stable. Different cable occurrences therefore have independent complete identities.

A core belongs to at most one pair. Screens can overlap without joining covered cores. Pair changes do not implicitly update screen coverage. Duplicate IDs/input members, missing screens, foreign cores and duplicate port/terminal bonds reject. Several distinct terminals can bond to one screen port. Unpaired cores, empty cables and screens with neither end bonded remain valid drafts.

One screen asserts continuous A/B ports. Only explicit bonds connect those ports to real terminals. Bonds must satisfy the corresponding cable overview end's device ownership or exposed-subsystem-terminal contract, including pinned privacy. A drain remains an ordinary conductor: its real terminal attachment can meet a screen bond; its name, coverage or colour does not create a connection. There are no fake screen conductors, third ports, inferred earth/chassis bonds, conditional/broken screens, resistance, construction ratings or safety/compliance claims.

## Validation, exact edits and reuse

SetCableStructure validates the full replacement and retains its exact previous value for localized undo. It checks indexed cable ownership, real core membership, screen references and bond endpoint/exposure. Equal valid local replacements preserve revision, redo and checkpoints; pinned bodies remain read-only even for equal proposals. A closed CablePreview carries the original session revision, complete candidate and exact commands.

Existing cable assignment/transfer reviews retain construction. Releasing/transferring a paired or covered core rejects until its structure is resolved explicitly; changing overview ends revalidates bonds even when every affected core end is free. Grouping-only removal requires an explicit construction clear first. The headless command API can clear construction and remove the cable in one exact transaction; low-level whole-cable removal retains the complete removed body for undo. Removing a screen with retained bonds rejects rather than cascading. Label reconstruction preserves the structure.

Structure is included in immutable reusable cable bodies and ordinary cable revision comparisons. Adoption and rebinding recheck external bonds and exposure. Losing an interface used by a local cable bond rejects atomically. Make local retains ancestry; rollback and undo restore exact bodies, mappings, core indexes, parameters and pins. Expanded-object budgets include pairs, screens, their two ports and bonds. Publication remains outside project undo.

## Desktop review and physical output

Edit → Cables and cores… retains its existing grouping workflow and adds Pairs, screens and bonds for an existing cable. Create/apply the cable grouping first. A captured bounded pool permits up to 32 new identities of each structure kind per review; existing groups retain their IDs. Preview cable structure shows complete before/after records; Apply uses the existing shared action, monotonic input stream, history and dirty/lifecycle guards.

Grouping and construction drafts are mutually exclusive until Apply or Cancel. Editing any control revokes client Apply; invalid matching previews revoke the retained server proposal before parsing. Foreign/replaced reviews cannot retarget it. Failed previews retain exact user references, including a screen explicitly removed while a bond still refers to it. Source-owned cables are read-only. Dialog IME/composition and asynchronous replies remain protected. No route, symbol, anchor or construction artwork is added.

ConnectionCable has a distinct immutable construction report record. ContinuityReport adds actual screen ports and explicit bond nodes/edges; it never traverses pairs or coverage. Actual physical wires and A/B attachments remain unchanged. The new reports.cable_structure.export action uses the existing captured chooser/download lifecycle and freshness checks. cable-structure.csv format v1 emits pair_member, screen_member, screen_port and screen_bond rows, preserving both unbonded ports and literal identities/labels. Existing wire/terminal/cable exports retain their exact formats and physical counting meanings. No part-backed BOM is implied.

## Storage and follow-through

Project v26, reusable electrical body v8 and subsystem library v6 carry optional cable structure. Older envelopes reject the new field even when empty, and reject new body versions. Null, unknown fields, malformed IDs, dangling references and invalid ends reject; canonical ordering is by cable/local identity and real core identity. Content without structure retains its earlier canonical envelope; published older bodies are unchanged. Nested symbol envelopes remain independently validated through project v26.

Feature logic lives in separate construction model, transport, UI-control and report/CSV modules. Existing controller/envelope owners remain below the ADR 0104 800-line extraction trigger. The shared browser entrypoint keeps its existing registration/lifecycle exception; no new host mode is introduced.

This completes the initial R3 pair/screen/bond semantics. Artwork, pair polarity/twist specifications, nested/sectional screens, physical clamp details, terminal capacities and manufacturer parts require later contracts. Next roadmap work joins hierarchy overview and detail without inferring connectivity from drawings.
