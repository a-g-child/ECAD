# 0125 — Native menu reliability and shared review dialogs

Date: 2026-11-20

Status: accepted

## Menu and chooser reliability

Dismiss workspace menus when focus actually arrives outside them, on an outside
pointer press, or through the existing Escape/command paths. Do not dismiss on an
empty focus-out transition. A menu summary can blur without the command button
receiving focus; closing then hides the pointer target before release/click.
The previous deferred `activeElement` check still allowed this race. Keep native
buttons and local arrow/Home/End/Escape behavior; action dispatch and captured
targets remain unchanged.

Attach project and CSV native choosers to their originating workspace window.
Keep the blocking picker on its existing worker thread, without holding the
document mutex while the OS panel is open. Preserve dirty/revision guards and
normal guarded save/open/export behavior. Show waiting/cancellation status rather
than leaving cancellation silent. Chooser errors retain the existing outer
operation's finally/unlock path.

## Shared review presentation

Reuse Preferences' header/body/footer treatment for captured engineering reviews.
The shared frame moves the existing title, content, error and actions without
recreating inputs or changing listeners, proposal tokens, approvals or commands.
Headers stay visible, evidence scrolls in a bounded body, validation remains in a
visible band, and Cancel/Preview/Apply actions stay in a fixed footer. Apply is the
primary action and remains disabled until its existing reviewed proposal permits
it. Empty error areas take no space.

Use shared density/surface tokens, aligned compact fields and checkbox labels.
Normal reviews use up to 680 px; richer mappings/comparisons use up to 900 px,
always bounded by the viewport. Do not hide IDs, source restrictions, affected
routes or approval evidence to imitate a smaller dialog. Exclude radio, colour
and hidden controls from generic text-input sizing.

This rollout covers junction/splice creation, wire endpoints, cables/cores,
terminal bridges, wire numbering, manufacturer/cable parts, subsystem adoption,
connection labels and hierarchy editing. Form-based project/profile/default
dialogs and specialised catalogue/symbol/template surfaces keep their existing
owners; additional migrations must preserve native form submission and their
specific layout contracts. The four project/profile/default/sheet forms were
subsequently migrated in [ADR 0126](0126-shared-form-dialog-presentation.md).

## Verification and limits

Browser regressions hold the pointer down through an empty focus gap before
activating Preferences and a File command. Real Rust-backed electrical workflows
exercise review/preview/edit/cancel/undo, compact/dark Comfortable presentation,
long scrollable evidence, visible errors and fixed actions at 960 × 640.

The opt-in native dialog smoke uses the real Tauri/WKWebView and IPC path with
temporary projects. It repeats cancellation, a chooser failure, a successful open,
and Preferences activation after each result. Only debug smoke mode with an
explicit valid temporary directory can script chooser outcomes; normal debug and
release builds use the actual parented OS panel. The fixture waits for frontend
controls to exist before retaining DOM references.

Scripted chooser results do not establish physical Finder-panel interaction.
Actual OS panel presentation/cancellation and Linux/Windows interaction remain
manual acceptance work. Current local gate results are recorded in the checklist.
