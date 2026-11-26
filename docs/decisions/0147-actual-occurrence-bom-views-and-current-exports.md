# 0147: Actual-occurrence BOM views and current exports

Status: implemented, 2026-11-23. Bounded UI4.2 delivery.

## Actual inventory and exact revision quantities

The existing headless `DeviceBomReport` and `CableBomReport` snapshots now have
registered report actions and a shared desktop report surface. Inventory counts
actual devices or cable assemblies once. Unassigned equipment, empty cables,
free-ended spare cores and accepted-but-unverified declarations stay visible.
Drawings and unused source bodies never add physical rows.

An expandable quantities table groups exact part definition/revision references,
independently of occurrence rows and potentially identical order-code text. Device
quantities are devices; cable quantities are assemblies, not purchase lengths.
Checked declarations retain their bounded modeled-data meaning, not certification
or procurement approval. Existing part mapping and publication behavior is unchanged.

Occurrence rows show the actual identity/scope, selected manufacturer/order code,
exact source and status. Expandable details retain contact-to-terminal/spare maps,
real cable-core mappings, attached/free ends and modeled compatibility findings.
Existing finding descriptions are reused rather than introducing a second ruleset.
Inspect uses the existing captured real-object navigation owner, including
equipment with no drawing placement. It never guesses among sheet appearances.

## Captured report lifetime

The bridge projects display DTOs separately from core reports and project storage.
The panel retains its project session and revision. Pending fields, tools, IME,
modals and definition editors protect navigation/export. Callbacks recheck report
identity, open surface, project, revision and blockers immediately before action.
Changed documents mark a report stale and disable links/exports until explicit
Refresh. Refresh retains the report family, uses the current revision and does
not adopt a later selected object's identity. Foreign projects require a new report.

Report observations, browsing, refresh, inspection and export remain outside
project undo. No new document/library schema or part selection command is added.

## One shared current-value export path

Five unbound registered actions expose device/cable BOM views and three explicit
CSV formats: device BOM, cable BOM and cable core mapping. Inventory becomes 143.
Reports, command search, the pinnable Review BOM group and current report buttons
share the registry/dispatcher. Device-inventory CSV remains a distinct older
classification/terminal format.

The existing one-shot export protocol now captures a typed connection/device/cable
report family. It uses existing current-value CSV encoders and freshness checks;
completion never rebuilds a newer report under an old token. Replaced/cancelled/
replayed tokens and changed/reopened observations reject. Native destination and
client checks, protection of the project path, atomic CSV writing and browser
downloads reuse the existing implementation. Web requests cannot supply paths.
Historical encoder APIs remain explicit headless operations; this UI exposes
current exports only. Native transport names remain compatible with existing CSVs.

## Layout and ownership

Reports use the existing bounded overlay and leave canvas/pane geometry intact.
Quantities and mappings expand within its scroll area; wide literal identities
scroll horizontally instead of stretching the workspace. The wire-list-only
header export is hidden for BOMs, whose own explicit export controls name their
formats. The Review group uses existing versioned pin/dropdown preferences.

`WorkspaceReports` composes tracing and BOM owners with shared captured adapters,
keeping the frontend root at 790 lines. It is optional during early control
initialization, preventing access before construction. The central dispatcher
remains 729 lines; report creation and metadata live in cohesive report modules.
Review root composition before growth above 800 lines.

## Verification and remaining scope

Bridge tests compare all three CSVs against headless encoders and check actual
counts, exact source quantities, generic/empty/spare content, one-shot completion,
cancellation, pending fields, stale/undone/reopened observations and native project
destination protection. Existing export regressions protect legacy formats and
client/IO failure behavior. Isolated panel tests reject pending/stale/foreign/
closed/replaced controls and preserve refresh identity. Real browser cases cover
report views, device/core-map downloads, stale/pending controls and captured
inspection. Aggregate gates and native/platform limits are in the checklist.

Terminal/cable connection exports, fixed-link authoring, subsystem catalogue
import/placement/publication, shared manufacturer catalogues, procurement and
material lengths remain separate work. This slice does not claim measured large
report performance or physical native interaction acceptance.
