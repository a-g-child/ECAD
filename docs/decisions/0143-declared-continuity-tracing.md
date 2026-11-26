# 0143: Declared continuity tracing

Status: implemented, 2026-11-22. Completes the bounded UI4.1b continuity integration.

## Scope and authority

The unbound registered `reports.continuity` action starts from one real terminal,
conductor, terminal anchor or wire route. Its canonical physical seed uses the
same validated ownership rules as physical tracing. `ContinuityTrace` selects the
seed's component from the existing revision-bound `ContinuityReport`; it neither
rebuilds connectivity in the frontend nor assigns persistent net identities.

Physical conductor endpoints, installed terminal bridges, fixed device-local
internal links and explicit screen ports/bonds remain typed members. Screen ends
A/B share the declared screen's continuity. Screen coverage and cable/device
membership add no conductor connections. Unbonded screens cannot be reached merely
by selecting a covered core. Free wires and isolated terminals remain valid seeds.
This is declared fixed continuity, not switching-state simulation or an electrical
safety/operational analysis.

The bridge reuses the captured trace envelope with a physical/continuity mode and
separate relationship rows. Relationship keys preserve device-local or cable-local
owner identity, screen end and relation kind. These composite keys are presentation
identities, not fabricated `ObjectRef` values. Only actual terminals and owning
cables are participant inspection targets. Terminal sheet locations reuse typed
anchor ownership and retain repeated placements; the UI does not invent artwork
for bridges, internal links or screens.

## Shared UI and navigation

Reports, Review Inspect's compact dropdown, command search and captured
terminal/wire/anchor/route menus share registry availability and dispatch. Existing
ribbon pins and default track sizes are unchanged. The shared connection trace
panel shows Physical objects separately from Declared relationships, with explicit
bridge, fixed-link, screen-port and screen-bond labels and real participant links.
Exact composite IDs remain in relationship tooltips.

Physical and continuity modes share project/revision freshness checks, pending
field/IME/tool protection, original-revision sheet activation and detached callback
rejection. Refresh retains both the original physical seed and the chosen mode;
a newly selected object cannot replace the seed. Stale relationships disappear
with physical rows until explicit refresh. Project replacement requires a new
trace. The existing report envelope remains a bridge read DTO; no persistence
schema, source ownership, edit command, undo entry or physical wire is added.

## Ownership review

The cohesive read-only report/export dispatch family now lives in `report_actions`,
after the central dispatcher's input/repeat/editor/registry/revision validation.
Export requests retain their original action and context. This fulfills ADR 0142's
required extraction before continuity. The central dispatcher is 811 lines; retain
its validated command match for this slice, with all report logic extracted.
Before another command family or growth above 830 lines, extract a cohesive
placement or layout family without duplicating the common validation path.

Frontend `ActionAvailability` owns shared eligibility presentation. The composition
root is now 763 lines and only wires policy/controller owners. This resolves ADR
0142's frontend extraction trigger. Keep new feature behavior in cohesive owners;
review again before another family pushes the root above 800 lines.

## Verification and limits

Headless tests cover bridges, fixed links, screen bonds/ports, physical wire
membership, covered-core isolation, invalid seeds and stale observations after
undo/reopening. Bridge tests cover explicit participant identities, repeated sheet
locations, physical/continuity separation, missing/wrong/stale/replayed seeds and
pending inspector guards. Isolated frontend tests cover relationship rendering,
exact navigation, mode-preserving refresh and stale/pending/replaced callbacks.
Real Rust browser cases cover relationship navigation, physical-mode comparison,
original-seed/mode refresh after a different selection and protected property input.
Current full/UI/desktop gate outcomes are recorded in the implementation checklist.

Physical native pointer/IME/accessibility, other-platform runtime and large-component
performance remain separate validation. Bridge/internal-link/screen artwork,
direct selection of those relations as trace seeds and device switching semantics
remain outside this bounded flow.
