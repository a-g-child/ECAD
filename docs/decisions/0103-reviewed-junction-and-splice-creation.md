# 0103 Reviewed junction and splice creation

Date: 2026-11-19

Status: implemented through the headless core and bounded desktop review; actual verification and platform limits belong in the [capability checklist](../implementation-checklist.md#recorded-verification).

## Classification and real terminals

Extend the [topology contract](../electrical-topology.md) with source-owned `DeviceKind`: equipment, junction or splice. Legacy devices default to equipment. Classification is independent of designations and symbol artwork; it never joins different terminals. Immutable source equality, placement remapping, adoption and device/terminal label reconstruction preserve it. There is no ordinary project mutator that bypasses pinned ownership to reclassify an existing source device.

The first creation flow produces one classified device and one real terminal. It can attach zero to 128 explicitly chosen free conductor ends; zero is an intentional draft. Existing A/B identities, wire numbers, physical values and cable memberships remain intact. Repeated ends reject, while choosing both free ends of one wire deliberately creates a self-loop with both report attachments preserved. Occupied ends require the existing separate endpoint review. Cable and hierarchy/interface validation remain mandatory; the desktop marks pinned wires and cable cores unavailable in this creation flow.

## Captured creation and all-view geometry

The initially unbound `project.junctions.create` action is shared by Edit → **Create junction or splice…**, command search and remapped keyboard input. It captures the original project/session revision, fresh device/terminal IDs, free-end catalogue and route/view identities. Preview retains the complete new device, chosen ends and commands. Commit neither generates new identities nor discovers connections from the pointer, coordinates, labels or current selection.

Current routes require an anchor matching each real attached endpoint. This slice creates no anchors or symbol placements, so every existing route of a chosen wire requires explicit removal approval, including hidden views. The review lists those routes and their view labels; missing, extra or duplicate approvals reject. A selected wire's routes are removed once even when both A/B ends are chosen. Unrelated geometry stays exact. Symbol placement and redrawing are separate subsequent operations. Mid-route wire splitting and automatic junction-dot placement remain outside this slice.

One application transaction removes approved routes, inserts the device/terminal and attaches the specified ends. Its exact localized inverses restore every route, identity and free end on undo or late failure. Preview itself changes neither document nor history/checkpoint. Stale/equal-content undo contexts, foreign/replaced reviews and replayed input IDs reject. An invalid matching Preview clears the older proposal before parsing options; a foreign review cannot invalidate the current one. Cancel and shared placement cancellation preserve redo.

Pending reviews participate in native dirty/revision guards, editor/tool locks, save-as protection and the shared monotonic action stream. Dialog controls protect text/IME composition; editing any field or approval disables Apply until a fresh Preview succeeds. Replies must match the still-active review before updating its UI.

## Storage and physical output

Project v24, reusable electrical body v6 and subsystem library v4 carry the optional typed device classification. Present null, unknown kinds/fields and new fields/bodies in older envelopes reject. Content without classifications retains its earlier canonical capability choices. Nested symbol schemas remain independently validated inside the new outer envelope; publication never rewrites an immutable earlier body.

`ConnectionReport` exposes device kind separately from actual conductor A/B endpoints. Continuity still follows real terminals and explicit fixed links. The Electrical explorer labels new objects as Junction or Splice without changing their designation. **Reports → Export device inventory CSV** uses the existing captured chooser/download and revision checks, with a separately selected `device-inventory.csv` format. Inventory v1 has format/project/device/kind/designation/terminal/terminal-number columns, one row per real terminal or one blank-terminal row for a terminal-free device. All cells are quoted and LF terminated; generic classifications do not assert manufacturer parts or BOM quantities. Existing wire, numbered, physical, terminal and cable CSV formats retain their meanings and headers.

## Limits and revisit conditions

The creation dialog does not place a drawing dot or symbol, split a physical wire/core, alter cable overview ownership, expose a subsystem interface or supply a terminal-capacity/part rating. Existing-device reclassification UI, richer per-view anchor placement, installed terminal bridges and pair/screen/bond structure remain separate work. Extend creation layout policies only with explicit coordinates, all-view review and exact geometry history; never infer a junction from a crossing.

## Maintained integration boundaries

The feature's planning, review protocol, transport rows, dialog and browser workflows have separate cohesive modules. Three existing integration owners remain above the repository's 800-line review threshold for this slice:

- [Desktop controller](../../crates/ecad-bridge/src/controller.rs), 871 lines: retain one auditable request/input/lifecycle guard order while delegating feature logic. Before adding another review family, review/extract a cohesive pending-review lifecycle owner, preserving native dirty/revision keys and guard ordering.
- [Bridge envelope DTOs](../../crates/ecad-bridge/src/dto.rs), 849 lines: retain centralized strict Request/Response tags while feature payloads live in their own modules. Before adding another transport family, extract the snapshot/scene DTO group without changing external field names or unknown-field rejection.
- [Browser entrypoint](../../apps/desktop/tests/editor.test.mjs), 908 lines: retain one serial fixture/process lifecycle and registration boundary; the new workflows live in their own file. Before another backend lifecycle mode or second host is introduced, extract the startup/process helpers with equivalent cleanup and readiness checks.

These are bounded integration exceptions, not places to add feature business logic or more inline workflows.
