# 0116: Electrical and Review ribbon groups

Status: accepted for the next bounded UI1/UI2 rollout.

## Decision

Give working electrical and delivery operations named homes using the shared group dropdown and workspace pins from [ADR 0115](0115-drawing-arrange-ribbon-pins.md). Electrical contains Devices, Wiring, Connections, Cables, Hierarchy and Parts. Review contains Inspect, Export CSV and Revision updates. Existing Drawing, Edit, Reports and palette access remain available during migration.

Every group has a complete dropdown and separate pin/unpin, order and reset controls. Wiring defaults to Wire/Endpoints; labels, route editing and numbering remain reachable through their named groups. The Cables entry opens the existing core/spare/construction workflow. Review exports explicitly name existing formats; device inventory does not imply manufacturer BOM export. Revision updates use the existing symbol/template/bundled-subsystem reviews, without implying a subsystem catalogue or automatic adoption.

All commands reference existing action IDs and use the registry, captured dropdown context and dispatcher. Availability, pending-field completion, proposal validation and exact document history remain owned by the existing workflows. Presentation and pinning add no electrical mutators or persistence schema. The action inventory remains 126 and project/body/library versions remain 31/9/7.

Distinct shared SVGs identify cables, endpoints, numbering, junctions, terminal bridges, labels, hierarchy, return navigation, device/cable part mappings, diagnostics and exports. Labels remain alongside icons. These are code-native assets under the existing checked icon contract.

## Workspace behavior

Groups reserve their configured widths inside the current 96 px ribbon; excess pins remain in the dropdown. All nine new groups share the existing local versioned preference payload. Resetting one group preserves other groups, including Drawing Arrange. No pane boundary or camera changes when switching ribbons or changing pins.

Ribbon activation resolves stable definition IDs rather than numeric positions, so adding tabs does not retarget the Template or Symbol editor. The last sheet-context ribbon choice is retained in memory across definition-editor visits. Returning to the sheet restores that choice; ordinary selection updates do not reset it. This is separate from persisted pin choices and does not claim persisted active-tab selection after reload.

## Remaining work

Library placeholder cleanup, the duplicate File ribbon, broader drawing/template/symbol pinning, pane presets, context actions, complete semantic icon coverage and missing headless-to-desktop workflows remain in the [UI integration plan](../ui-integration-plan.md). New groups improve access to working flows; they do not supply Make local, fixed-link authoring, manufacturer BOM export or subsystem catalogue publication/placement.
