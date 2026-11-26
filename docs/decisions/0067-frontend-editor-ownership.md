# 0067 — Frontend editor ownership

Status: implemented; verification is recorded in the implementation checklist.

## Context and decision

The shared editor shell exposed too many unrelated responsibilities in `main.ts` and the template controller. Keep the working vanilla TypeScript composition, but give projection updates, selection, reply effects and field transactions concrete owners. Avoid a generic editor plugin framework before another working editor needs it.

`SnapshotReconciler` owns the current bridge projection and applies revision changes, selection reconciliation, paper updates, pending-inspector recovery and retained editor updates in order. It exposes the destination surface before measuring SVG content. Pane-only replies retain mounted fields and scroll. `ReplyEffects` handles dialogs, reports, messages, tools and navigation after snapshot reconciliation. `main.ts` composes these owners and retains action orchestration and inspector presentation.

`SheetSelection` owns selected targets, object/view membership, inspection sequencing and guarded selection changes. Inspector reads capture their context; superseded reads cannot replace a newer inspection. Pending field completion preserves its original targets and lets the last requested canvas selection win. `SheetTools` composes the existing tool controllers without changing their coordinate, preview or commit contracts.

`DesktopInput` owns browser focus/composition/key delivery and delegates to existing tool handlers and the core router. `CommandPalette` captures context when opened and uses registry availability and the existing dispatcher. Native input and lifecycle delivery still share the existing transport and monotonic IDs.

The template controller retains selection and interaction coordination. `TemplateFieldDraft` captures and closes property proposals, coalesces concurrent completion and retains invalid pending input. `TemplateNavigator` projects the catalog and template structure through owner callbacks. `templatePictureTarget` adapts captured artwork/cell picture proposals. These owners do not add document authority or another selection model.

## Source boundaries

- `workspace/`: shell, retained pane/tab hosts, command surfaces, input, snapshots and reply effects.
- `bridge/`: transport and DTOs. Picture DTOs live here rather than depending on a property widget.
- `shared/controls/`, `shared/text/`, `shared/tools/`: reusable controls, content/format contracts and working gesture helpers.
- `editors/sheet/`, `editors/template/`: editor-specific adapters, selection, inspector and draft ownership.

Existing rendering, project navigation and gesture implementations remain at the source root where moving them would add cosmetic churn. Move these when changing their ownership, rather than introducing compatibility re-exports. Browser imports point to the real modules.

The template controller remains about 510 lines: its constructor composes retained content, field completion and interaction adapters around one selection. This is a reviewed size exception, not permission to add unrelated responsibilities. Review it again when adding another tool or lifecycle operation; extract a cohesive interaction/lifecycle owner if the controller grows. The composition root is about 445 lines, down from 777.

## Extension and verification

Future symbol, pinout and other visual editors must supply real retained content, selection/status, coordinate/style adapters and guarded bridge lifecycle behavior to the shared shell. Text controls and primitive gestures come from the shared modules; validation, committed edits and undo remain in Rust. No empty editor registrations or speculative service framework are added.

Existing Rust-backed browser regressions cover selection/revision ordering, delayed previews, pending-invalid fields, IME, native lifecycle recovery, pictures, template publication, history and tab retention. Run the full/core, UI and native-host gates after the extraction. There is no persistence or bridge-request schema change in this slice. Multiple projects, multiple template drafts, split groups and durable workspace restoration remain separate extensions.

Revisit these boundaries when a second real visual editor needs the same owner contract, or when a concrete interaction/lifecycle addition grows the remaining controller. Share demonstrated behavior rather than imposing schematic or template assumptions on future editors.
