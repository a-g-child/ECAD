# 0128 — Floating-style workbench surfaces

Date: 2026-11-20

Status: accepted

## Decision

Present the ribbon, browser and inspector as inset cards over a common canvas
surround, following the supplied SolidCraft reference. Shared tokens own 8 px
insets/gaps, 10 px corners and light/dark shadows. Selected ribbon tabs use compact
rounded selection surfaces. The center document strip and lower canvas corners
follow the same geometry. Keep drawing paper and explicit document colours
independent of the application theme. Dark mode uses darker card/chrome surfaces
against a lighter canvas surround, with fields and raised controls between them.

The shell still owns one grid for every sheet, template and symbol editor.
Panels remain anchored to those tracks. No duplicate panels, absolute-positioned
canvas overlays, dragging, resizing or pane-placement storage is introduced.
Existing open/collapsed widths and the 96 px ribbon body remain; the ribbon row
adds its top inset and the workspace reserves its own gaps. Density/theme and
ordinary selection changes do not alter those tracks. Collapse intentionally
reclaims the existing pane track through the current registered action.

Rounded surfaces clip their own content. Native command dialogs remain in the
top layer with their existing bounds, focus and Escape behavior. Gutters belong
to the shell, outside drawing hit testing. Mounted controls, draft/revision
guards, retained cameras and exact history keep their existing owners.

This is the floating visual treatment of anchored workbench surfaces. Freely
positioned inspectors, detached panels and floating tool hosts require their own
focus, selection-picking, drag bounds, placement persistence and input contracts;
they remain later work rather than being inferred from the new appearance.

## Verification

Real Rust-backed checks cover 1360 × 880 and 960 × 640 in Light/Compact and
Dark/Comfortable: inset geometry, unchanged 96 px ribbon, actual gutter hit
queries/clicks, unchanged selection/document, inspector focus, keyboard rails,
restored center bounds, bounded dropdowns and screenshot review. Existing shared
sheet/template/symbol editor checks protect drafts, navigation, camera and
pointer geometry. Local gate results and native-host limits are recorded in the
implementation checklist.
