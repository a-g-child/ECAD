# 0107 Live connection-label core

Date: 2026-11-19

Status: headless foundation implemented. Bounded desktop authoring, actions, composition and import review are now implemented in [ADR 0108](0108-desktop-connection-label-authoring.md). Verification belongs in the [capability checklist](../implementation-checklist.md#recorded-verification).

## Identity and ownership

ConnectorProfile is immutable complete schematic geometry, addressed by separate definition and revision identities. Each contact has a profile-local stable ContactId and an independent printed identifier. Contact kind is explicit; front/rear, mating and wiring faces are declarations, not inferred manufacturer compatibility. An optional opposite face supplies a complete same-contact position map and its own outlines. Rotation never changes mappings, contact gender or electrical identity. Local copies receive a new reference; existing labels remain pinned. Publication, recommendations and shared profile catalogues are not introduced in this slice.

ConnectionLabel is an additional sheet-owned representation of one real device occurrence. Its complete map contains every exact profile contact, either mapped to a distinct terminal of that exact device or explicitly unmapped. It never invents terminals, wires or assignments. Schematic sheet placement, immutable profile presence, style roles, complete mappings, supported face and geometry arithmetic are validated before mutation. Referenced profile/device/sheet deletion rejects. Existing atomic source adoption validates the complete candidate, so deleting a referenced mapped terminal also rejects rather than finding another terminal by number.

Profiles and labels belong to DrawingDocument. Reusable electrical bodies reject drawing-bearing content, including profiles without placed labels. They therefore cannot silently acquire per-project layouts or lose data during publication. Devices and conductor memberships remain authoritative electrical objects.

## Exact intent and live values

Label presentation stores exact integer micrometre origin, clockwise quarter turns, integer scale percentage (10–1000), a face/table/combined composition choice and independent text/stroke Appearance. These are source intent, not a renderer cache. Geometry transforms use checked i128 intermediate arithmetic and checked i64 output. Scaling rounds to nearest micrometre, ties away from zero. Face glyph positions rotate; future text composition must keep glyph text upright under the existing text contract.

Appearance resolves through the existing object, view, named-style and project hierarchy. Whole-label edits retain sparse overrides exactly, including values equal to inheritance. Style removal checks label references. Generic drawing selection and PropertyState editing do not yet include labels; the complete appearance is the exact localized history carrier in this slice. Desktop creation must copy appearance presets only when creating a new representation, then retain subsequent explicit intent.

ConnectionLabelReport derives from actual occurrence/terminal/conductor identities in ConnectionReport. It includes every profile contact, all attached ordered ends, genuine free destinations, actual opposite terminals, wire numbers, complete physical fields and actual cable membership. A self-loop contributes both A and B ends. Unmapped and mapped-but-unconnected contacts remain distinct. Repeated representations never add equipment or conductors to physical reports. Reports retain their originating session revision and expose freshness checks; generated values are not serialized. Single-label projection builds one electrical snapshot; the desktop batch now shares one snapshot across all labels.

## Commands and persistence

Application commands bundle/remove an immutable unused profile and upsert/remove a complete label with exact localized inverses. A closed ConnectionLabelPreview validates a read-only candidate and commits only its original revision through Document. Explicit real-device creation is a separate operation. Normal edits do not publish a library body or edit derived connection text. Rollback restores removed profiles before restoring their former label uses.

Project v28 adds an optional strict connection_labels envelope with explicit profile and label persistence DTOs. Unknown fields, null envelopes, duplicate identities/mapping keys and dangling references reject. Older versions reject the new key even when empty. Earlier compatible projects retain their canonical version and omit the key. Nested electrical body v8/library v6 remain unchanged. Transport DTOs are still a separate future integration; exact numeric editor values must cross that boundary as strings. The ADR 0106 bridge-envelope extraction trigger still applies before adding its next transport family.

## Reviewed legacy geometry candidate

The adapter reads Pinout Generator document_version 1 JSON, with strict known root/item fields, bounded input and explicit integer micrometres per source unit. It supports pin/socket contacts, rectangles/keys, local paths and circle/ellipse outlines approximated by 64 segments. Dots, arbitrary rotations, older profile-only formats, unknown fields/kinds, malformed counters and invalid/ambiguous geometry reject. Unit conversion rounds to integer micrometres and reports rounding; curved conversion reports its approximation. Local contact identity derives from the source item ID within the new profile reference.

Front/rear stays unverified; no universal mirror or physical accuracy is inferred. Every legacy contact label/colour and the original label_options value are returned separately for review, with explicit diagnostics. They never become electrical terminal mappings, signal assignments, physical wire colours or an ECAD label template. No source file is modified. A future desktop import review must display these diagnostics and unapplied data before bundling the immutable candidate. This adapter is not an automatic migration, a file chooser or a visible import workflow.

## Review triggers

Revisit the profile/body boundary when reusable drawing instantiation or shared profile publication is implemented. Revisit geometry primitives before accuracy-sensitive exports; polygonal curves are schematic only. Add field ownership, shared controls, text layout/overflow and captured input guards with desktop authoring rather than exposing generated text as editable fields. Complete the seven-contact end-to-end desktop acceptance in the [connection-label contract](../connection-labels.md) before marking R5 delivered.
