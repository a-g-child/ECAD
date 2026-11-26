# 0099 Physical conductor fields and core marks

Date: 2026-11-18

Status: implemented; current verification is recorded in the capability checklist.

## Source owned engineering values

Implement physical colour, nominal cross-sectional area and core marks from the [field contract](../electrical-fields-and-numbering.md). Each conductor owns an optional validated `CoreMark`, ordered `PhysicalColours` list and exact `NominalArea`, grouped in `ConductorPhysical`. Missing values remain unspecified. These fields do not infer safety roles, sizing, manufacturer compatibility, cable capacity or installation length.

Marks and descriptions preserve literal case, punctuation and leading zeroes. They contain 1–128 Unicode scalar values, without controls or surrounding whitespace. Colours contain one to three distinct ordered descriptions; a comma in a description does not split it. Area stores a positive integer number of square micrometres across the nonzero u64 range. Decimal mm² input uses at most six fractional places, rejects overflow/signs/exponents and never rounds. Display and transport use exact strings. Graphical colour, stroke width, route geometry and terminations remain independent.

The three stable property identities address real conductors through the existing inspector and command workflow. Core mark is optional text, colour uses three shared composite text controls, and area uses a single decimal mm² control. Clear means explicit absence. Changing a colour component proposes the complete ordered list for every applicable selected conductor; mixed placeholders clear when that replacement begins. Invalid input stays available for correction or Escape; mixed selection, captured revision, field completion, text/IME and exact undo follow the established property contracts.

Physical attributes are source-owned, unlike project wire numbers. Pinned occurrences expose them read-only; an equal-value no-op changes no history. Make local permits edits while retaining ancestry, and compound command undo restores the exact pin and physical values. Materialization copies attributes to independent occurrences. Source comparison reports changed conductor bodies, and explicit revision adoption replaces physical values while compatible project wire numbers survive separately. Other occurrences remain pinned to their chosen bodies.

## Cable local marks and history

Present core marks must be unique within their current cable. Equal marks in different cables or on standalone conductors are valid. Property edits check the current cable, and cable insertion/grouping checks the complete target membership in deterministic identity order. Errors identify the cable and both conflicting conductors. Transfer previews reject collisions before Apply, without erasing marks, allocating replacement markings or changing wiring.

Transfers, release from a cable and removal of a grouping retain each conductor's physical body. The cable dialog reviews grouping; physical fields are edited in Properties. Application command batches can combine deliberate marking changes and grouping changes with full candidate validation and exact undo. Ordinary ordered property edits are not a simultaneous mark-swap solver. Removal/undo and source adoption retain exact complete conductor values through the existing localized inverses.

## Versioned storage and immutable libraries

Projects containing physical values, including values present only in bundled source revisions, use project v22. Conductor records carry a distinct optional `physical` DTO with literal descriptions, optional mark and exact string `nominal_area_um2`. Values install before cable validation and pinned-instance binding. Older envelopes reject physical field presence rather than ignoring it. Legacy projects load unspecified attributes and retain their earlier canonical envelope when no physical capability is needed.

Reusable electrical bodies use nested body v4 when physical values are present, retaining body v3 for older content. This nested version is independent of the older top-level reusable project v4 envelope. Library v2 permits these bodies; mixed catalogs retain old bodies exactly. Library v1 rejects body v4/physical records. Unknown data, invalid/duplicate markings, malformed lists, numeric rather than string areas and overflowing values reject before exposing a project/catalog. Publication still preserves immutable bodies and recommendations under the existing cooperating-writer protocol; project undo cannot retract publication.

## Reports and explicit CSV format

Connection reports capture physical attributes once per actual conductor. The live table shows mark, physical colour and nominal area separately from project wire number and stable identity. Bundled source bodies and drawing copies add no physical rows. Missing values stay blank in outputs.

Existing legacy and numbered CSV encoders retain their exact headers and bytes. Explicit physical-format encoders extend numbered columns with `core_mark`, `physical_colours_json` and `nominal_area_mm2`. Colour is a JSON string array inside a normally escaped CSV cell; area is canonical exact decimal text. Every output kind retains stable ID ordering, multiplicity, spare/empty states and historical/current observation rules.

The separately registered **Export wire list CSV with physical fields** action retains the chosen format and report behind the existing export token. Browser download and native chooser use `wire-list-with-physical-fields.csv`; replaced/stale tokens and changed clients retain the existing guards. The old two choices remain available. Terminal/cable physical encoders are headless; this slice adds no new desktop destinations for them.

## Remaining scope

Reviewed batch numbering remains next under R3. Controlled colour vocabularies, AWG, material/strand/rating data, cable types/capacity, manufacturer assignment and junction/splice/shield/pair/bridge semantics remain separate work. This slice supplies explicit descriptions and marking validation, not an electrical analysis or compliance engine. Revisit mark/text conventions and area resolution only with a concrete workflow and migration policy; measure workloads before adding caches or a marking index.
