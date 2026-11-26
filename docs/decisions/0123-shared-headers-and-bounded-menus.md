# 0123 — Shared headers and bounded menus

Date: 2026-11-20

Status: accepted

## Decision

Keep the shell's 30 px menubar, 96 px ribbon and 35 px pane/editor-header tracks.
Use readable 12 px pane titles, 9 px supporting tags, full title tooltips and
consistent SVG collapse/tab-close controls. Header controls remain on the same
registered pane/tab actions and retain accessible names and saved layout state.

Main and project/symbol context menus share icon, label, effective-shortcut and
selection-check columns. Reuse ribbon presentation metadata for action glyphs,
with explicit workspace-only glyphs. Registry projections continue to own
availability, descriptions, disabled reasons and effective shortcut text. Icons,
shortcut hints and checkmarks are decorative; command names remain stable.

Main menus use native details/summary and button semantics. Their popups scroll
inside the viewport with a bounded width and shared 32/36 px Compact/Comfortable
minimum row heights. Labels may wrap; important names are not truncated to make
room for shortcut text. Context-menu placement remains clamped to the viewport.
Keep command ordering and all registered action IDs unchanged.

Scope navigation to the menubar: Down/Up open a disclosure and browse enabled
entries, Home/End reach its enabled ends, Left/Right move between menus, and
Escape closes and returns focus to the summary. Opening one menu closes its
siblings. Pointer/focus departure dismisses menus without running an operation.
Ignore composition and modified keys; suppress repeated native Enter/Space
activation. Command dispatch remains on the existing shared action path, and
project/symbol context menus retain their captured identities/revisions.

Focus departure uses the focus event's destination. A native focus transition can
run microtasks before `activeElement` reaches its destination: dismissing then
can hide a menu entry before its click. When the destination is unavailable,
defer the active-element check until the native focus cycle finishes.

## Boundaries and revisit conditions

This is presentation and local control navigation, not a new command registry,
keymap or native OS menubar implementation. There are no new actions, schema or
preference migrations. Navigable preferences shipped separately in [ADR 0124](0124-navigable-workspace-preferences.md).
Native menu accelerators, shortcut editing and a larger vertical ribbon remain
separate scope. Revisit menu
width/grouping with measured localization and command-growth evidence; preserve
viewport access and complete labels rather than silently hiding commands.

## Verification

Real Rust-backed browser checks cover long menus at 960 × 640, disabled-entry
skipping, wrap/end navigation, sibling dismissal, focus return, live shortcut
projections, native activation, composition/repeats, pending text and unchanged
history, both densities/themes, fixed header/pane bounds and context-menu target
capture. The implementation checklist records aggregate gates and platform limits.

The later [native reliability fix](0125-native-menu-reliability-and-review-dialogs.md) supersedes the focus-departure implementation: an empty focus gap must not dismiss a pointer command. Menus now dismiss on actual outside focus arrival instead.
