# 0115: Drawing Arrange ribbon pins

Status: accepted for the first bounded UI1 command group.

## Decision

Drawing → Arrange has one complete dropdown for Move, Rotate, Mirror, Align and Distribute. Separate pin and ordering buttons configure the visible ribbon without executing an operation. Move/Rotate/Mirror are the default pins. Reset restores that group’s defaults. The group retains its existing four command slots and reserved width; at most four saved pins are shown, with additional pins still available in the dropdown. Unpinning every command retains the group trigger. Template and symbol groups are not made customizable by this slice.

The registered, unbound `workspace.ribbon.customize` action opens these controls from View and command search. It is a nonmutating drawing-context request and is allowed alongside pending sheet properties. It does not complete fields or enter project history. Group menu invocation retains the existing captured-context dispatcher path; pin controls are ordinary workspace preference fields rather than document commands.

Top-level menu headings now preserve pending property input like command buttons do. The eventual selected command retains its existing explicit completion/validation policy. Both the customization trigger and preference controls respect composition and active-operation locks; menu activation ignores repeated/composing Enter/Space. Keyboard focus and native dialog Escape/return behavior remain shared with other command menus.

## Preference and presentation boundaries

Local workspace pins use `ecad.ribbon-pins.v1`: a versioned object containing group keys and ordered action-ID arrays. Installation validates the complete candidate. Other groups and unknown saved action IDs are retained; unavailable IDs are explained and excluded only from the current rendered buttons. Duplicate/malformed/future-version payloads remain stored unchanged and customization is read-only until explicit Reset ribbon preferences. Failed writes retain session choices with a visible session-only notice. External storage changes reload through the same validation path.

Preferences have bounded sizes and do not belong to authoritative projects, library bodies, undo/checkpoints or dirty-close prompts. Resetting a malformed/future payload explicitly replaces it; ordinary group resets retain preferences for other groups. Pin actions cannot infer a different selected object or resolve a new document revision.

Command names, descriptions, availability and shortcuts come from the existing core registry projection. The shared action presenter updates descriptions, shortcut badges and disabled reasons on both menu and pinned controls. Disabled reasons remain readable even when execution is unavailable; pin controls remain usable without an electrical/drawing selection.

Shared SVG paths now have checked TypeScript names and explicit Delete/Close/Pin/Unpin/order artwork. Delete and Close no longer use a generic properties fallback. Shape/command silhouettes retain labels and do not rely only on colour.

## Follow through

The rest of UI1 and UI2 remain in the [UI integration plan](../ui-integration-plan.md): more semantic icons/groups, broader customization, adaptive layout and better electrical/review placement. Current persistence versions remain project v31/body v9/library v7. No new model editing capability, global toolbar framework, theme, panel preset or native OS menu parity is implied. A later rollout should reuse the shared group/preferences/control modules and preserve the current captured action and editor-context contracts.
