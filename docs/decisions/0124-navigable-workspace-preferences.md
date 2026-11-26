# 0124 — Navigable workspace preferences

Date: 2026-11-20

Status: accepted

## Decision

Expand the existing registered preferences surface into three implemented pages:
Appearance, Layout and Measurement units. View/search show Preferences. Retain
the stable `workspace.appearance` action ID and existing appearance-settings host
request so keymaps, router guards and definition-editor delivery keep working.
The action count remains 130, and schemas remain 31/9/7. The declarative registry
table stays at 840 lines; this changes existing metadata, not a new action family.

Use a bounded modal with category tabs, search, a content column and one footer.
Categories use local vertical tab navigation; controls retain native radio and
checkbox behavior. Search matches real page/field labels and aliases, highlights
matching fields, and Enter focuses a matching control. Primary+F focuses search.
Escape clears a nonempty search first, then cancels the dialog. Composition and
repeated native button activation remain protected. No unfinished shortcut,
input-device or other placeholder categories are shown.

## Preference owners and edit contract

Each page holds a candidate over its existing owner. Appearance and pane layout
preview live. Measurement units are staged until Apply: the existing exact-length
owner can reject a unit change while an unfinished length is invalid. Validate
and apply units before advancing other preference baselines, retaining all
candidates and the dialog if validation fails. Exact pending values and document
data retain their current owners; changing display units never edits the project.

Apply advances changed owners only and keeps the dialog open. OK applies and
closes only on success. Cancel/Escape restores the latest applied appearance and
layout baselines, including newer external commits; it does not roll back an
earlier Apply. Reset edits only the selected page's candidate and replaces
unsupported storage only after explicit Apply/OK. Existing pane/preset controls
and unit pickers continue to save immediately through their existing owners.

Keep appearance/layout version-1 keys and the existing plain-string units key.
Unsupported values are retained until explicit page reset/apply; ordinary choices
remain available for the session. Storage failures report session-only choices
and advance that owner's session baseline. The independent stores are best-effort
writes, not one atomic filesystem transaction. Do not rewrite unchanged owners
when applying another page.

Appearance and layout storage events synchronize committed choices across open
windows without replacing an open local preview; Cancel restores the latest
baseline. Unit display keeps its existing per-window runtime owner and is loaded
from its saved key on reopen/reload. Live unit synchronization across already-open
windows remains separate work because invalid local numeric drafts must retain
their unit interpretation.

## Boundaries and revisit conditions

These are workspace preferences outside project undo, drawing defaults and
immutable library publication. Layout previews intentionally change pane tracks;
category/search navigation does not. Keep layout preview in the shared shell
owner. The dialog blocks background editor actions through the existing guards.

Shortcut editing, broader input preferences, visual layout cards and optional
floating tool hosting remain separate slices. Extend navigation only with real
owners and tested validation/cancel behavior, not empty settings scaffolding.

## Verification

Real Rust-backed browser checks cover category/search keyboard ownership,
composition, visible field choices, per-page reset, preview/cancel/apply/reload,
untouched store preservation, invalid numeric drafts, storage recovery/failures,
cross-window layout baselines and existing drawing/template/symbol integration.
The implementation checklist records aggregate gates and platform limits.
