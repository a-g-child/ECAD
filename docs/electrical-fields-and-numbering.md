# Electrical fields and wire numbering

Status: the manual project wire-number slice is implemented through the existing property workflow, v21 persistence, reports and an explicit extended export choice; see [ADR 0098](decisions/0098-manual-project-wire-numbers.md). Physical attributes and cable core marks are also implemented with project v22, nested body v4/library v2 and an explicitly selected physical-field export ([ADR 0099](decisions/0099-physical-conductor-fields-and-core-marks.md)). Reviewed batch numbering is implemented through captured conductor selection, final-map validation and one exact command ([ADR 0100](decisions/0100-reviewed-batch-wire-numbering.md)); junction/splice/shield/pair/bridge semantics are defined by the [topology contract](electrical-topology.md), whose first fixed-link/continuity slice is implemented headlessly, with implementation ordered in the [roadmap](roadmap.md). [ADR 0097](decisions/0097-electrical-field-ownership-and-wire-numbering.md) records the ownership choice.

The working model identifies each conductor by `ConductorId` and stores its ordered optional A/B terminals. Cable membership groups those same conductors. This contract adds editable engineering values without changing identity, connectivity or drawing geometry.

## Field meanings and ownership

| Field | Meaning and owner | Absence |
| --- | --- | --- |
| Conductor ID | Existing immutable project identity; all references continue to use it | Never absent for an existing conductor |
| Wire number | Optional project-owned label on one conductor occurrence, including a cable core or spare | Unnumbered draft |
| Core mark | Optional physical core marking, owned by the conductor body; its uniqueness scope is its current cable | Unspecified marking |
| Physical colour | Optional ordered list of literal insulation colour descriptions on the conductor body | Unknown or unspecified |
| Nominal cross-sectional area | Optional positive exact area on the conductor body | Unknown or unspecified |
| Cable designation | Existing cable label, independent of core marks and wire numbers | Existing constructor rules apply |

A wire number labels one physical conductor, not a terminal, signal, net, route or A/B end. It remains the same in every view and report. Two conductors attached to one terminal retain independent numbers. Both-free spares may be numbered. A/B order conveys no signal direction. End-specific sleeve text requires a separate future field.

Wire numbers form explicit occurrence parameters in the authoritative project, addressed by existing conductor ID. Use a typed optional field or typed project-owned record, with reference validation; a presentation cache or unvalidated custom-property bag cannot own it. Published subsystem bodies contain no project wire numbers. Placing or duplicating an occurrence creates unnumbered conductors. Existing occurrences retain their numbers when compatible source-local IDs retain their placed IDs during adoption. New conductors start unnumbered; removed conductors lose their number in the same command, and undo restores it exactly.

This is a narrow extension to pinned-instance ownership: editing a wire number is permitted on a pinned conductor without Make local because it changes only that project's occurrence parameter. It cannot change the source body, revision binding, ancestry, terminations or physical attributes. Make-local and forgetting ancestry preserve numbers. Publication does not export project numbers into a reusable body; body construction must explicitly exclude these occurrence parameters. Unrelated source-derived fields retain their existing restrictions.

Physical colour, area and core mark belong to reusable electrical bodies. Pinned occurrences expose them as read-only until explicit Make local or revision adoption. A future wire/cable type can supply reviewed values, but there is initially no live style/default inheritance for these fields. Drawing colour and stroke width remain independent representation properties. Copying appearance presets, moving routes or reassigning sheets never changes engineering values.

## Text validation and uniqueness

Wire numbers and core marks are optional text. A present value contains 1–128 Unicode scalar values, has no control characters and has no leading or trailing Unicode whitespace. Internal spaces and punctuation are allowed. Preserve case, leading zeroes and Unicode exactly; reject invalid input rather than trimming, case-folding or normalizing it. Clear is an explicit typed absence; a blank text value is invalid. UI controls may translate an intentionally cleared field to absence before submitting a proposal.

Present wire numbers are unique across all real conductors in one project, including pinned occurrences, spares, cable cores and conductors outside the current sheet/subsystem. Compare exact stored text: `W001` and `W1`, or `W1` and `w1`, are distinct. Unnumbered conductors do not collide. Bundled source bodies and drawing copies do not participate. Project copies/branches have independent number namespaces even when their persistent project IDs match. Numbers are not cross-project identifiers.

Core marks are unique among present marks within one cable. The same mark may occur in different cables or on standalone conductors. A mark follows its conductor when transferring or removing cable membership. Validate the complete resulting target membership; reject a conflicting transfer with the cable and conflicting conductor IDs. Never erase or regenerate a mark to make a transfer succeed. Compound mark changes and transfers require one validated candidate and exact undo. Existing cable designation uniqueness rules are unchanged.

An ordinary property edit rejects duplicate wire numbers atomically. Applying the same number to several conductors fails; mixed selections skip only inapplicable objects. Read-only/invalid applicable changes fail the whole edit. Missing targets are errors. No-op assignments preserve redo and create no history. General ordered property edits need not solve simultaneous swaps; swaps and bulk renumbering use a dedicated batch operation.

## Physical values and units

Physical colour initially records 1–3 ordered, nonblank literal descriptions, each following the text bounds above. Examples are `["black"]` and `["green", "yellow"]`. Order preserves the entered base/secondary description; the data does not assert stripe proportions or an electrical safety role. Do not infer a palette code, protective conductor, signal class or renderer colour. A later controlled vocabulary needs an explicit migration/mapping contract. Repeated exact components are invalid.

Nominal area uses a dedicated positive integer type measured in square micrometres: `1 mm² = 1,000,000 µm²`. The storage range is `1..=u64::MAX µm²`; this is a numeric representation bound, not an engineering suitability range. UI decimal mm² input supports up to six fractional digits without rounding, grouping separators, signs or exponent notation. Thus `0.75 mm²` stores `750000 µm²`; zero, negative, overflow and excess precision reject. Canonical display omits redundant fractional zeroes. Bridge values use exact strings, never JavaScript numeric conversion.

Nominal area does not claim measured metal area, strand construction, diameter, resistance, ampacity or terminal compatibility. AWG is a different designation system and remains unsupported until a typed representation and conversion/provenance policy exist. Installation length is not derived from schematic route geometry. Material, voltage/current/temperature ratings, manufacturer parts and cable capacity require later contracts; missing values remain unknown rather than receiving invented defaults.

## Commands and review

The manual numbering slice adds one stable typed property applicable to conductors. Register it only with its real authoritative field, optional-text value kind and occurrence ownership rule. Inspection distinguishes uniform absence, a uniform value and mixed values. Conductor selection uses the existing inspector; resolving a selected route to its real conductor must be explicit and captured, rather than treating the route as an electrical field owner.

Committed edits use application commands and the shared property/action dispatcher. Preflight uniqueness on the complete candidate and revalidate during commit. Maintain any derived number index through insertion, deletion, rollback, undo/redo, adoption and load. An index is rebuildable and cannot become a second authoritative numbering store. A failed batch restores exact values and indexes. A completed edit leaves IDs, A/B terminations, cable membership, every view and source revisions unchanged.

**Number wires** uses a separately registered review operation. Capture explicit conductor IDs and the original project/session revision, deduplicate targets, and order by conductor ID. The first batch mode numbers only unnumbered selected conductors; replacing existing numbers is a separate explicit mode with old/new review. Inputs are a literal prefix/suffix, positive `u64` start/step and minimum digit width 1–20; pad decimal digits without truncation and reject overflow or a resulting invalid label. These are literal fields, not an expression language.

Generate the complete old/new map once, validate final uniqueness including unchanged and unselected conductors, and reject collisions without silently skipping numbers. A replacement batch can swap labels by validating/replacing the whole map atomically. Preview holds that closed map; commit neither reruns allocation nor substitutes current selection. Cancel, stale proposals, invalid inputs and no-ops preserve history/checkpoints/redo. Numbers are stored values: inserting, sorting, deleting or redrawing another object never renumbers existing conductors. Deletion frees a number for deliberate later reuse. Exact history restores the preceding valid assignment map, including deleted conductor parameters.

## Persistence and reusable revisions

Legacy projects load with every wire number absent. Loading never derives a number from ID order, labels, routes or cable position. Add a versioned project capability for present occurrence numbers, deterministic conductor-ID ordering, strict duplicate/reference/text validation and rejection of future unsupported data. Projects with no new content retain their earlier canonical envelope where the existing capability selection permits it. Clearing the final number can return to that envelope without losing unrelated newer features.

Keep persistence DTOs separate from domain fields and bridge values. An explicit record for a missing conductor, duplicate parameter entry or duplicate present number is malformed input. Load into a temporary validated candidate; failures preserve the active document. Offline save/reopen restores values exactly. Undo history remains session-local.

The first wire-number slice must not revise published subsystem bodies or their equality checks. Physical fields use project v22, nested body v4 and library v2 with source comparison, placement, adoption and make-local coverage. Legacy bodies have absent physical values. Adding those fields cannot silently rewrite immutable published revisions or turn an occurrence parameter into a source mismatch.

## Reports and compatibility

Report observations expose wire number separately from stable conductor ID. Number changes invalidate observations under the existing revision contract, including undo to equal contents and reopen. Reports count actual occurrences once and retain all attached ends and spares. Blank means unnumbered; a readable fallback may show the stable ID but must never export it as a wire number.

Preserve the current fixed-header CSV outputs as the legacy format. Add an explicitly named extended format when numbering ships: append `wire_number` to the wire list, terminal table and cable schedule. Each terminal row describes one conductor, so its number is the same for both ends; empty cables and unconnected terminals carry blank values. Select the extended wire format explicitly in the desktop export flow with a visible format label; retain an accessible legacy choice. Do not silently change the meaning or headers of an existing encoder. Report ordering remains ID-based, and freshness, quoting and deterministic encoding remain unchanged.

The separately selected physical format adds `core_mark`, `physical_colours_json` and `nominal_area_mm2` after numbered columns. Colour descriptions retain their component boundaries as a JSON array in a quoted cell, and nominal area uses exact decimal mm². Engineering fields never reuse drawing-style columns. Generated files remain derived output outside project undo and authoritative storage.

## Acceptance before implementation is complete

| Area | Required evidence |
| --- | --- |
| Manual values | Set/change/clear; preserve `W001`; exact case comparison; bounds/Unicode/control validation; missing targets and mixed selection failures |
| Uniqueness | Collision in another sheet/subsystem, cable or pinned occurrence rejects atomically; several absent numbers remain valid; no-op preserves redo |
| Identity and history | Numbered free/spare/attached conductors retain IDs/topology/routes; undo/redo restores exact values/index/checkpoint; late failure rolls back |
| Reuse | Two occurrences of one source accept distinct project numbers; placement is unnumbered; compatible adoption and Make local retain values; removal/undo restores exact parameter state |
| Storage | Old fixtures stay canonical; numbered project offline round-trip; malformed/duplicate/dangling records reject before replacing a live document |
| Reports and UI | Legacy CSV goldens unchanged; extended values and blank states are exact; stale export fails; captured edits reject delayed revision/selection changes and protect text/IME |
| Physical and batch validation | Exact area parsing/overflow, colour meaning, pinned field restrictions, collision during core transfer, final-map swaps, retained previews and cancelled/stale batch behavior |

Use the [local gates](testing-strategy.md#local-check-profiles) for implementation. Current implementation evidence and aggregate/platform limits are recorded in the capability checklist.
