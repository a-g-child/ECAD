# 0061 — Shared visual-editor tabs

Status: first bounded slice implemented: several sheet tabs and one retained template session. Multiple template drafts, multiple desktop projects and split groups remain follow-up work.

## Decision

Use one shell-owned tab row above the central editor, shared by project sheets and the template editor. Tab entries supply runtime identity, display/dirty state and their panel identity; the tab control does not depend on electrical geometry or template tools. An editor-specific workspace adapter binds those entries to real controllers. Future symbol, pinout, component and footprint editors should supply the same presentation information and implement their own guarded activation/lifecycle behavior when those editors exist. Do not add placeholder sessions or a plugin framework.

Keep controller ownership, open views and presentation state distinct. A sheet tab references the single project controller and shares project Save/Undo. Closing a sheet tab removes its view while preserving the loaded project, edits and history. Sheet cameras and selections are retained and reconciled against live objects. Closing the final sheet tab leaves an intentional empty workspace; ordinary snapshots do not reopen it. The compact sheet chooser remains available to open sheets, alongside the explorer and generated drawing-list links.

The first template session can stay open while sheets are active. The bridge tracks open versus active explicitly, projects lightweight retained-template tab metadata, and returns full template editing projections only when active. Inactive drafts remain in aggregate native dirty checks. Project Save/Save As/Undo target the project while the template is inactive; they cannot publish or discard its draft. Template Save still publishes independently and never adopts new sheet pins. Dirty template-tab close offers Save revision, Discard draft or Cancel; failed publication leaves the session intact.

## Input and identity

Register activate, close, next/previous, move-left/right and drag-reorder operations centrally. These are transient host requests, shared by tab controls, View menu and command search through the existing dispatcher and monotonic input stream. They are deliberately unbound by default; manual tab keyboard navigation uses arrows/Home/End for focus and Enter/Space for activation. Reordering is available through registered menu/palette operations as well as dragging. A scrolling strip and open-editor chooser keep every open tab accessible.

Explicit bridge activation carries the captured active context and a typed destination: project runtime handle plus sheet ID, template session epoch, or an empty project workspace. Handles are string DTOs, independent of titles, file paths, published revisions and project lineage. Save As preserves the project runtime handle; opening a replacement project changes it. Closed/foreign targets, stale revisions, pending template proposals and unfinished tools reject activation. The bridge cancels pending key sequences on successful activation. Switching never creates a document edit or undo entry.

Complete valid contextual template fields before leaving; retain invalid fields and their editor. Explicitly staged fields and active gestures must be completed or cancelled. Sheet selection and camera restoration remain frontend presentation state; authoritative models and histories stay in Rust. Existing editor surfaces remain mounted beneath the shared strip, preserving the current pane-collapse and fixed-height ribbon layout contracts.

## Bounds and revisit conditions

One project and one template draft remain the desktop limit. Opening another clean template replaces the current template session, retaining the existing explicit dirty guard. Native project Open still protects aggregate dirty state; a retained dirty template must be resolved before project replacement in this slice. Tab order/open views survive only the current frontend session; they do not enter project/template persistence or promise recovery after restart.

Expand the bridge's template-session ownership in stage 2 of [the editor tabs plan](../editor-tabs-plan.md), retaining explicit targets and shared publication services. Integrate the existing `ProjectWorkspace` as the sole project owner before supporting multiple native projects. A future visual editor adds a real destination/controller adapter, its contextual surfaces and lifecycle tests; it does not copy the tab-strip implementation or masquerade as a project sheet. Common editor surface mounting is now implemented by [decision 0063](0063-shared-editor-pane-host.md), preserving pane bounds and presentation/command separation.

## Verification

Bridge regressions cover inactive draft/history retention, project Save/Undo isolation, aggregate dirty state, wrong/closed/pending/replayed targets and copied projects with the same saved IDs. Browser workflows cover camera/selection restoration, tab focus/activation, reordering, closing views/empty workspace, mixed sheet/template switching, contextual field validation, dirty-close cancellation/discard and narrow-window bounds. Required local full/UI/desktop checks and their results are recorded in the implementation checklist; browser checks do not establish native shortcut/dialog behavior on other platforms.
