# 0108 Desktop connection-label authoring

Date: 2026-11-19

Status: bounded desktop integration over the [headless model](0107-live-connection-label-core.md). Actual verification belongs in the [capability checklist](../implementation-checklist.md#recorded-verification).

## One captured authoring review

The unbound registered action `project.connection_labels.edit` opens Edit → Connection labels and profiles. Menus, palette, remapped keys and canvas activation use the same registry/dispatcher. The review can create a real device with 1–128 terminals, bundle a project-local profile, copy a profile into a new immutable reference, import supported legacy geometry, place/edit a label, or remove only its representation. Device creation is a separate explicit operation; choosing geometry or placing another label never creates or rewires equipment.

A review captures its originating context/revision, fresh label/profile/device/contact/terminal identities and current project choices. A matching preview revokes the former proposal before parsing its complete replacement. Foreign review requests cannot revoke it. Commit dispatches only the closed validated proposal at its original revision. All label intent and sparse appearance overrides have exact application-command inverses. Profile edits create new immutable project-local copies; existing labels stay pinned until explicitly changed.

Pending reviews participate in dirty protection, native chooser revision keys, save-as, tool/editor guards and shared monotonic input IDs. Submitted accepted and invalid preview payloads are retained independently of authoritative project state. Unsubmitted field edits remain local to the webview; this is not autosave or crash recovery. Snapshot recovery after a webview reload restores the draft and captured identities; it requires a fresh preview before Apply. Submitted source text and invalid editor values remain recoverable. Cancel and failed commands preserve document/history/checkpoints. The dialog protects IME and clears its local proposal on edits; SVG actions own control input and reject native repeats and IME activation.

## Explicit profiles, maps and appearance

The generic-seven starting arrangement supplies two explicitly authored schematic face bodies. It is not manufacturer geometry or a general mirror operation. Custom contacts have stable local IDs, separate printed identifiers, exact positions, radii and kinds. Reference/opposite outlines use integer micrometre path coordinates. Copying preserves local contact identity within the new profile reference. Added contacts receive captured fresh IDs. Unsupported or invalid geometry rejects at preview without modifying the original body.

A label chooses a real device, schematic sheet, exact bundled profile, face/table/combined composition, numeric origin, clockwise quarter turns and face geometry scale. Changing its device or profile clears the draft mappings; every contact must be explicitly mapped or left unmapped. No pin-count or printed-number guess creates an assignment. Contacts are displayed in numeric-aware printed-identifier order with stable identity as the tie-breaker; canonical storage and electrical identity remain independent of that display order.

New labels copy the existing text and graphical stroke creation presets once. Appearance editing uses the shared FontPalette, colour controls and exact dimension controls. Named styles and sparse overrides resolve through object/view/named-style/project precedence. Default resets preserve the distinction from equal-valued explicit overrides. Generated electrical fields are read-only; electrical edits use the existing device, conductor and termination operations. Whole-label properties are available through its canvas action/context action and review list. Generic selection/move/bulk-inspector integration and pointer placement handles remain follow-through work.

## Live composition and overflow

Snapshot assembly captures one electrical connection report for the label batch. Each label retains every contact and every attached ordered conductor end, including self-loops, multiple wires, genuine free destinations and unconnected/unmapped states. Rows show actual wire numbers, cable/core descriptions, physical colours, exact nominal area and actual opposite device/terminal references qualified by functional scope. Unnumbered conductors and ambiguous device references retain identity fallbacks; routine terminal UUIDs are not printed as engineering designations. Electrical source changes refresh all affected labels through normal snapshot reconciliation; generated text is never persisted.

Face geometry rotates/scales using the checked core transformation. Contact identifiers and all other text stay upright, with styles resolved from the core. SVG composition uses shared text attributes and multiline rendering, measures actual font widths for wrapping, and expands table rows rather than truncating values. Headings are placed outside the measured face extent. Contact captions choose measured free space around contacts; crowded captions retain their values and receive a visible overlap diagnostic. Every row remains in the scene, including when its bounds exceed the paper. Conservative bounds overlap with title-block/template cells is also diagnosed without hiding values. These conditions have visible warnings and accessible diagnostics; the dialog's fitted preview shows the full composition. This is a schematic display warning, not print/PDF preflight or pagination. Font availability and measured browser layout do not establish production output parity.

## Reviewed legacy import

Import accepts pasted Pinout Generator document-v1 JSON with an explicit integer schematic unit conversion. The native adapter owns format/geometry validation. The review shows converted geometry, approximation/rounding/orientation diagnostics, every unapplied contact assignment/display colour and the original presentation options. Apply bundles geometry only. No terminal mapping, physical colour, signal assignment or label template is inferred from legacy text or pixels. Source files are not changed.

File chooser import, older profile formats, unsupported marks/arbitrary rotations, shared profile publication/recommendations and general label-template authoring remain extensions. Projects retain exact offline profile bodies and label intent in v28; electrical body v8/library v6 and existing physical report formats stay unchanged.

## Module boundary and next review

The strict bridge Request envelope was extracted from the central DTO module before adding this family, satisfying ADR 0106's extraction trigger. Profile values, label review rows, review orchestration and live scenes have separate modules. Frontend profile controls, mapping/appearance controls, review lifecycle and rendering are separate owners. The central controller remains below 800 lines; extract cohesive request guards/routing before another transport family pushes it over that threshold. Revisit the fixed composition when custom templates, output pagination or measured large-project workloads require it, and preserve the existing exact mapping/history contracts.
