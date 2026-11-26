# 0129 — Interface palettes and bottom editor pills

Date: 2026-11-21

Status: accepted

## Decision

Separate ECAD-owned interface palette tokens from layout/density tokens. Retain
Light/Dark/System as a mode independent of Verdant/Harbour/Kiln palette identity.
Use semantic colour roles in shared controls; sheet/template/symbol identity
cues use blue/violet/amber alongside icons and text. Keep document ink/paper and
physical conductor colours under their existing owners.

Reuse the existing preview/Apply/Cancel/reset/storage owner. Accept legacy v1
appearance payloads as Verdant; changed explicit saves write v2 under the existing
key. Retain unsupported bytes until explicit reset/apply. No project/bridge
schema or action inventory changes are introduced.

Move the single shared editor strip below the central editor and present each
entry as a rounded pill. Keep the shell's bounded center track and retained
mounted editors, with the same target/revision guards, dirty-close reviews,
keyboard navigation, overflow, drag reorder and cameras. Keep DOM order aligned
with the center-before-pills layout. The reserved bottom track is 40 px in both
densities; pane widths and 96 px ribbon remain unchanged. This intentionally
supersedes the top-strip presentation in ADRs 0061 and 0128.

SolidCraft was inspected for its styling approach, not imported. Its current
interface licence covers its UI/theme/look material and requires written
permission for use in another product. No permission is sought or assumed.
The [theme analysis](../interface-themes.md) records sources and future extension
boundaries. Built-in SolidCraft styles, arbitrary theme-file import and free
panel positioning are outside this implementation.

## Verification and revisit conditions

Offline contrast checks cover all six palettes. Real Rust-backed browser
regressions cover palette preview/storage, legacy migration/unknown data and
bottom geometry; existing editor tests protect retained sessions and input.
Run the normal local gates and record environment limitations in the checklist;
added tests do not imply successful browser/native execution.

Revisit the token roles when introducing a new visual control family; revisit
storage before adding custom theme files or per-window palette choices. Broader
palette rollout must preserve semantic error/selection meanings and actual
contrast, rather than replacing every existing literal colour indiscriminately.
