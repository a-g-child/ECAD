# 0144: Explicit repeated sheet placement

Status: implemented, 2026-11-22. Bounded UI3.5 delivery for schematic annotations,
new/existing device symbols and connection labels.

## Completion choices

One-shot Apply/Place remains the default. **Place another** commits the current
closed proposal, then prepares a fresh placement at the resulting document revision.
Its tooltip states both effects. Each further occurrence requires another explicit
commit; hovering, opening the next preview and cancellation do not create objects.
Escape/Cancel drops only the next uncommitted placement. Each committed placement
has its own coherent undo step. There is no persistent automatic-repeat setting.

Annotations retain literal content and exact position as a starting preview.
New-device symbols retain the exact body revision and pin-to-terminal-number
intent, generating fresh device, terminal, representation and anchor identities in
the existing bridge. The next designation advances its trailing digits, preserving
leading zeroes and skipping used names; suffix arithmetic uses BigInt. Without a
numeric suffix, suggestions start at 2. The suggestion remains editable.

An existing-device symbol intentionally retains that explicitly chosen real device
and terminal map while allocating a fresh drawing representation/anchors. This
never creates a second physical device. The chooser supports exact Place another
as well as the shared pointer/numeric placement panel.

Connection-label continuation is available only when creating a new label. It
retains the explicit device, immutable profile, terminal map, sheet, composition,
face/rotation/scale and appearance intent, substitutes the newly allocated label ID
and requires a new Preview before Apply/Place another. Device/profile changes keep
the existing mapping-reset policy. Editing/removing a label, profile creation/import
and connector-device creation do not acquire an implicit repeat operation.

## Identity, lifetime and input

The shared `PlacementContinuation` owner captures project session and source
context, then checks the actual committed reply against the current project,
revision and sheet/view before rearming. Pending fields, active tools/gestures,
IME, modals and definition editors prevent continuation. A changed document is
never silently rebased. If preparing the next placement fails, the already
committed object and its history remain intact.

Recipes contain creation intent, not proposal sessions/tokens, new physical IDs,
new label IDs or generated drawing IDs. Each fresh begin allocates new identities
through existing Rust validation and one monotonic input stream. The current
preview queue drains before each commit, so repeat does not re-query an older
pointer target or commit an old hover token. Numeric starting positions remain
exact strings; no automatic offset or geometry-derived connectivity is introduced.

Composition owns its input. Repeated activation keys cannot place extra objects;
ordinary multiline editing and native control navigation remain native. The sheet
panel's native footer order is Apply → Place another → Cancel. Wire source/bend/
finish stages remain the explicit UI3.3d flow ([ADR 0140](0140-wire-and-route-tool-guidance.md));
wires are not duplicated implicitly.

## Existing authorities and scope

This is a completion choice of the existing registered annotation, new-device,
representation and connection-label commands. Every commit still reaches the
same core registry/dispatcher and typed preview validation. No action ID, keymap,
command family, persistence schema, library operation or authoritative repeat
preference is added. Registry inventory remains 135. ADR 0143's extraction trigger
for the next new core command family remains applicable; the central dispatcher
is unchanged. The composition root is 775 lines, with continuation policy in its
cohesive shared owner. Review its composition before growth above 800 lines.

Structured template runs and symbol-definition artwork keep their existing editor
creation contracts. Persistent arrays, repeated wire creation, cross-project
recipes and durable placement preferences remain separate features.

## Verification

Isolated tests cover captured scope, pending/foreign/reopened/changed-revision
rejection, exact designation suffixes, narrow recipes, fresh sessions and tokens,
one-shot completion, Escape and protected native text/IME/repeat behavior. Real
bridge regressions verify independent annotation/device identities, stale token
rejection and exact per-placement undo. Real Rust browser cases exercise repeated
text, new devices, explicit existing-device representations and connection labels,
including fresh reviews, retained mappings and independent undo. Current gate
outcomes and native/platform limits are recorded in the implementation checklist.
