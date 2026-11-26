# 0120: Appearance foundations and shared segmented choices

Status: accepted for the first production compact-workbench slice.

## Decision

View/search expose one registered Appearance preferences action in drawing, template and symbol contexts. Its unbound Document-scope handler produces a typed host request, obeys active-tool/editor guards and preserves pending sheet properties. The action inventory becomes 130; project/body/library versions remain 31/9/7. Appearance choices do not complete document fields, change drawing styles or enter project undo.

The first surface contains real Theme (System/Light/Dark) and Density (Compact/Comfortable) choices, using shared native segmented radio groups. A single Appearance page does not require an empty category rail. Broader category/search navigation and additional preference owners remain later work.

Theme and density changes preview immediately in the current window. Cancel/Escape restores the latest committed preference baseline; Apply persists the candidate and advances that baseline; OK applies and closes. Reset appearance stages System/Compact until Apply or OK. Reset followed by Cancel cannot overwrite stored preferences. Existing immediate pin/layout controls retain their own established contract.

## Preference boundaries

`ecad.appearance.v1` contains a strict, bounded version-1 payload with theme and density. Unsupported/malformed/future data retains its exact stored bytes; ordinary Apply keeps a session-only baseline until explicit Reset followed by Apply replaces it. Write failures keep session choices with visible feedback. Stored appearance loads in the main and detached-library entries. Storage events update other windows; an open local preview stays intact and Cancel restores the new committed baseline. System follows local media changes without rewriting the saved choice.

Semantic tokens cover chrome/panels/raised surfaces/fields, text/muted/error colours, hover/selection, control sizing and density. Drawing paper, scene colours, imported assets and project style values remain separate. Shell tracks, ribbon height and pane widths retain their existing contracts. Comfortable increases shared tree/control spacing; it does not choose another pane layout or invoke Fit.

## First existing workflow

The existing grid dialog uses the shared header/footer, compact aligned rows and native Dots/Lines radios. Its measured target width is 380 CSS px. Checkboxes remain independent, spacing keeps exact unit handling, validation retains invalid text, and Apply still updates only the captured editor's grid preferences. Shared drawing/template/symbol grid and exact snapping behavior remain unchanged.

The radio component uses fieldset/legend and native inputs/labels with unique group names. Arrow keys, Space, focus and checked state remain browser-owned; there is no extra global shortcut listener or hidden compatibility select. The initial shared inspector pass uses readable labels, tokenized fields and balanced row padding. Larger semantic ribbon icons/tree object icons and floating tool rehosting remain separate follow-through.

## Maintainability

The existing declarative built-in action table is 840 lines after this one metadata entry. It remains a bounded exception: metadata only, with handler behavior in owning modules. Extract workspace/navigation registrations at the next new workspace action family or before the table reaches 900 lines. The shared radio and appearance owners are small cohesive modules; no plugin or general settings framework is introduced.

See the [visual direction](../ui-integration-plan.md#visual-direction-compact-workbench), [action model](../keyboard-actions.md) and [verification record](../implementation-checklist.md#appearance-foundations-and-segmented-choices).

The later [navigable Preferences window](0124-navigable-workspace-preferences.md) adds Layout and Measurement units while retaining this appearance owner and the stable registered action ID.
