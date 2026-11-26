# 0118: Registry-backed command discovery

Status: accepted for the next bounded UI1/UI2 delivery.

## Decision

Command search uses labels, stable action IDs, descriptions, registry keywords/categories and real ribbon/menu locations. The bridge projects category and keyword fields directly from each registry definition alongside its existing description. These are additive read-projection fields, not project data or another action authority. Registry inventory remains 129 and project/body/library versions remain 31/9/7.

Queries normalize Unicode compatibility characters, case and whitespace, then require every word to match. Exact labels/IDs rank first, followed by label prefixes, label-word matches, exact keywords and other metadata matches. Normalized label and stable action ID break ties deterministically. Disabled actions remain discoverable; empty searches list commands, while unmatched searches explain that there are no results. Fuzzy matching and new action aliases are not included.

Results show description, effective shortcut, location and the current owner's disabled reason. Locations derive from the same ribbon and menu definitions used to render those surfaces. Electrical and Review are preferred over legacy duplicates; the active definition editor takes precedence for shared actions. Commands with no separate surface identify command search and their registry category. Menu metadata is extracted into a shared definition module so search cannot invent an independent menu catalogue.

Inactive symbol/template commands use an applicable-editor explanation rather than being labelled planned merely because the project drawing projection cannot run them. Existing supported/availability policies still determine execution; this does not implement unfinished controls.

## Input and execution

Down/Up browse enabled native result buttons and return to the search field. Enter in search invokes the highest-ranked result only if available; an unavailable first result never silently runs a lower-ranked command. Native button activation remains available. Repeated activation keys are suppressed locally, while composition keys and ordinary text input retain their native behavior. Escape retains native dialog dismissal, except during composition. No global shortcut listener is added.

Opening search retains its original editor, targets and revision. Filtering/ranking/navigation do not select another drawing object or mutate the design. Chosen commands continue through the existing dispatcher and field-completion/closed-proposal rules, with normal history and exact undo. Locations do not change ribbon selection or bypass editor guards.

## Follow through

File consolidation, broader command icon/pin rollout, context/ownership actions and missing engineering workflows remain in the [UI integration plan](../ui-integration-plan.md). Search does not create catalogue, publication, BOM export or Make-local capabilities. The current light shell and pane geometry remain unchanged outside the explicitly opened search dialog.
