# 0063 — Shared editor pane host and status

Status: implemented first slice; verification is recorded in the implementation checklist.

## Decision

The desktop shell owns one explorer pane, one center area, one inspector pane and the shared editor tab row. `EditorSurfaces` mounts editor-owned navigator, canvas and inspector content into these slots. A registered surface supplies pane labels and optional header content; it does not create its own pane boundaries or collapse controls. Sheets and templates are the current real adapters. Future symbol/pinout editors use this contract when their controllers exist.

Inactive editor content remains mounted and hidden, preserving controls and transient state. The template workspace no longer overlays a second three-column grid above the sheet workspace. Pane tracks and collapse preferences remain shared workspace state. Activation updates the accessible region/pane names and visible content; existing revision-bound tab activation and pending-field guards still decide whether navigation is allowed. Mounting never changes a document or its history.

Selection and zoom status are retained by editor identity. Inactive render/resize callbacks cannot overwrite the active footer. Templates report cell/artwork selection; sheets report their own selected objects. Zoom uses the rendered SVG transform relative to CSS's 96 pixels per inch and millimetre scene units in both editors, rather than the previous sheet-only arbitrary reference width. It is a display scale, not a promise of calibrated physical monitor dimensions. A sheet with no open canvas reports no zoom.

The shell's Select focus callback targets the active surface. Template field completion and busy controls remain scoped to template-owned content; moving the controls into common panes must not apply template busy state to sheet controls or bypass the shared action registry.

## Boundaries and follow-up

This is a small content-mounting contract, not an editor plugin framework or new session owner. One desktop project and one retained template draft remain supported. Separate selection models, coordinate adapters, bridge DTOs, commands, previews and history ownership are unchanged. Common inspector organisation, field-completion convergence, command-area simplification and orchestration extraction follow the [UI task list](../ui-layout-tasklist.md).

This replaces decision 0061's temporary common-surface-mounting deferral. Revisit mounting if an editor needs several center surfaces or split groups; preserve retained state and guarded activation rather than reintroducing an editor-specific workspace overlay.

## Verification

Rust-backed browser coverage checks one retained pair of pane boundaries across sheet/template navigation, active selection and rendered zoom, background resize isolation, camera retention, invalid-field navigation guards, dirty-close choices, shared collapsed panes and narrow-window bounds. Existing contextual inspector, gesture, table and document workflows remain required. Native host checks and browser automation do not establish native interaction parity on Windows/Linux.
