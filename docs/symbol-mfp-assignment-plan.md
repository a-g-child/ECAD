# Symbol, MFP and pinout assignment tidy-up

Status: implemented; focused mapping and UI smoke checks passed; broad aggregate gates limited by local executable startup stalls, 2026-11-29.

The mapper has accumulated several separate jobs. Its purpose will be to choose
an MFP for a target symbol and establish the reference-pin correspondence.
Automatic mapping is the normal path; custom connections are the exception.
This document records the agreed change. The current UI is recorded in the
[implementation checklist](implementation-checklist.md).

## Hierarchy and boundaries

The library/navigation hierarchy is:

```text
Symbol
  Assigned MFPs
    Associated connection labels / pinout maps (future integration)
```

A generic symbol can have several MFP assignments. These relationships link exact
reusable revisions; they do not copy MFP declarations into the symbol body or
change the ownership of real devices, terminals and conductors. Existing source
identities and reuse remain intact.

| Owner | Responsibility |
| --- | --- |
| Symbol library/editor | Symbol artwork, reference pins and the MFPs assignable to that symbol |
| MFP library/editor | Manufacturer identity, catalogue connection references, technical declarations and future associated label/pinout definitions |
| Assignment mapper | Target symbol, selected MFP, automatic/custom reference correspondence and saving that assignment |
| Project application | Compose the selected correspondence with actual terminal identities; validate and commit one undoable occurrence assignment |
| Properties / diagnostics / reports | Independent requirements, compatibility findings and BOM information |

Connection labels and pinout maps will be assignable beneath an MFP when that
integration is implemented. They will use its connection identities and compose
through the saved MFP binding to live project terminals. Their authoring and
placement will have their own surfaces. No label/pinout controls or unused
scaffolding are added to this mapper now. Existing generic labels remain usable.

## Minimal interface

```text
Assign manufacturer part

Symbol     [current target / symbol picker]
MFP        [current part] [Browse MFP library…]
Mapping    [Automatic | Custom]

3 of 3 reference pins matched

                                  Cancel    Apply
```

The automatic view contains only these controls and a short mapping result.
Symbol/MFP selection uses the existing library selection controls. Manufacturer
and order code identify the MFP; revision identities remain in the captured data.
There are no large empty image panels or an always-visible connection graph.

Custom mode reveals the shared two-sided connection graph, with the symbol's
reference pins on the left and the MFP's connection references on the right.
Users can connect, disconnect and replace links with mouse or keyboard. A small
unmatched count identifies what needs attention. Unused MFP connections are
allowed and do not require a separate spare-contact form in this surface.

Remove the device selector, declaration editor, requirement editor, unverified
acceptance checkbox, compatibility-finding list, catalogue-details section,
current-device BOM and the two library-default checkboxes from the mapper.
These functions retain their owners above; collapsing them within the mapper
is not the intended tidy-up. MFP creation/editing belongs in the MFP library.
Default-part management belongs with the symbol's assignment list, outside this
dialog. Retain existing default recommendations during migration.

### Entry points

| Opened from | Symbol target | MFP selection | Save destination |
| --- | --- | --- | --- |
| Symbol library | Fixed to the captured symbol revision | Choose or change | Reusable assignment for that symbol |
| Schematic symbol | Fixed to the captured occurrence and its symbol revision | Choose or change | That occurrence only, with project undo |
| MFP library | Choose the target symbol | Current MFP preselected | Reusable assignment for the chosen symbol |
| Standalone mapper | Choose the target symbol | Choose or change | Reusable assignment for the chosen symbol |

Show a fixed target as readable text, rather than an enabled selector that can
retarget the operation. Applying from a schematic does not publish a library
change or update other occurrences. Library saves do not silently adopt changes
in existing projects. Changing an editable source retains the normal pending-edit
handling; stale callbacks cannot change a newly selected pair.

## Automatic and custom mapping

1. New symbol/MFP pairs start in **Automatic** and compute their mapping as soon
   as both sources are available. There is no required Auto map button press.
2. Match unique, identical reference strings: `1` to `1`, `2` to `2`, and so on.
   Do not use row order, contact count, geometry, function notes or inferred
   electrical roles. `01` and `1` are distinct references.
3. Use the existing typed distinction between checked contacts and catalogue
   connection references. Both are valid structural mapping endpoints. For the
   Neutrik example, references `1`, `2`, `3` can match immediately; GND/HOT/COLD
   remain descriptions rather than matching keys or inferred capabilities.
4. Duplicate or unmatched references stay unresolved. Show one short result,
   such as **2 of 3 pins matched — use Custom to map pin 3**. Require each symbol
   pin to resolve to a distinct MFP connection before saving; allow extra MFP
   connections without adding extra symbol pins. Custom links use stable endpoint
   IDs; invalid or indistinguishable source references must be corrected in the
   owning library rather than bypassing source validation.
5. **Custom** starts from the current correspondence and enables manual links.
   An existing saved custom map reopens intact in Custom mode. Opening the
   mapper or refreshing a preview never replaces it with automatic results.
6. Switching back to Automatic is an explicit request to use reference matching.
   Keep the custom draft recoverable until Apply/Cancel; switching modes must
   not silently destroy pending manual work. Store the chosen mode and explicit
   resolved links so later loading does not guess the designer's intent.
7. Capture the exact sources and effective links in the final proposal. Commit
   that proposal without re-reading recommendations or rerunning matching.

## Structural mapping and electrical validation

The current library `SymbolPartMapping` already distinguishes checked contact
IDs from informational catalogue connection IDs and supports exact-reference
matching. The occurrence review instead exposes the electrical
`DevicePartState` editor, which makes informational connections read-only and
adds requirements/acknowledgement controls. Sharing the graph alone did not
resolve that boundary.

The replacement exposes one structural correspondence model across entry points.
Missing voltage, current, role or interface declarations do not disable reference
mapping, produce a checklist in this dialog or require an acceptance checkbox.
Unknown electrical data remains recorded as Unverified and available in the
appropriate diagnostics/report views. The application adapts the assignment
policy explicitly; it does not fabricate ratings or quietly discard findings.

Known incompatibilities with existing requirements still reject coherently, with
one concise actionable message and a route to the owning diagnostics/properties
surface. Internal validation remains in place while its authoring UI moves out.

For schematic use, compose symbol pin IDs through the occurrence's existing
pin-to-real-terminal bindings. Account for undrawn terminals and unused MFP
connections in the application adapter. Preserve terminal IDs, connected ends,
route geometry and symbol placement. If an assignment requires a separate
terminal/topology edit, preserve the current document and explain that prerequisite;
do not put a topology editor into this mapper.

## Data and compatibility work

- Keep reusable symbol/MFP assignments separate from immutable source bodies,
  and occurrence assignments separate from library defaults/publication.
- Bundle the exact connection-reference identities and names used by a project
  assignment, its resolved links, source revisions and mapping mode. Offline
  reopen and later editing must not depend on the external MFP catalogue.
- Preserve existing custom links, requirements, physical contact maps, defaults
  and independent label bindings. Treat legacy maps without mode metadata as
  retained custom maps; new pairs use Automatic. Never rematch old assignments
  solely because this UI has changed.
- Migrate existing project assignments through actual stored bindings. If a
  required catalogue-reference snapshot is unavailable, retain the assignment
  and report the missing source when editing; do not invent reference identities.
- Use explicit versioned migrations for any new assignment/reference snapshots.
  Reuse captured contexts, ordered drafts, closed proposals, IME protection and
  exact transaction/history behavior.

These are required data changes to support the simpler workflow, not permission
to remove current validation or to manufacture checked contact declarations from
catalogue references.

## Implementation sequence

| Slice | Work | Completion evidence |
| --- | --- | --- |
| 1. Assignment contract | Define the reusable/occurrence adapters, reference snapshots, mode intent and legacy migration; update the older UI/acknowledgement policy decisions | Neutrik catalogue references map without electrical declarations; legacy/custom and offline assignments retain exact bindings |
| 2. Minimal library mapper | Reduce controls, fix the symbol when launched from its library, run automatic mapping on pair selection and reveal the graph only in Custom | Pick an MFP and save matching references without extra forms or an Auto map click; retain custom links and other MFP options |
| 3. Schematic integration | Capture the selected symbol/occurrence; use the same structural UI and compose into one project command | Reassign only that occurrence, with unchanged wiring/layout, exact undo/save/reopen and stale-target rejection |
| 4. Consolidate and document | Remove the old review form from this action, keep owner-specific editors/report access, rename entry points consistently and update current-behavior docs | All entry points follow the same small workflow; no duplicate requirements/BOM/declaration controls remain |

The roadmap owns scheduling; this table defines dependencies within the tidy-up.
Label/pinout-to-MFP integration follows separately after the assignment boundary
is established.

## Acceptance and verification

- From a symbol library or schematic, the target symbol is fixed for the entire
  operation; repeated symbol occurrences retain distinct captured targets.
- A fresh matching pair opens in Automatic, shows a short success result and
  saves without a manual Auto map command or unverified acknowledgement.
- Catalogue-only references `1/2/3` are usable mapping endpoints. Missing ratings
  remain unknown in reports and do not become checked capabilities.
- Missing, duplicate and non-equivalent references cannot create guessed links;
  Custom resolves the exception and round-trips the exact chosen connections.
- Extra MFP connections and simplified symbols do not create duplicate equipment
  or remove real terminals, undrawn contacts, wires or existing label bindings.
- Existing custom mappings, older projects, offline reopen, mode switches,
  failed/stale operations, cancellation, IME and undo/redo preserve exact state.
- The ordinary path fits a compact dialog in light/dark themes and narrow
  windows; the manual graph appears only when requested.
- Implement focused domain/application/adapter/bridge tests, run real browser
  workflows for every entry point plus `cargo xtask ui-smoke`, and record exact
  commands. Run the broad persistence/history gates when the assignment schema
  and command adaptations are integrated. Documentation-only planning needs no
  application test run.

This direction replaces the mapper presentation and acknowledgement expectations
in [ADR 0165](decisions/0165-shared-occurrence-part-mapping.md) and the relevant
parts of [ADR 0110](decisions/0110-captured-manufacturer-part-mapping.md) and
[ADR 0158](decisions/0158-symbol-manufacturer-mappings.md) when implemented.
Implementation and verification are recorded in ADR 0166 and the implementation checklist.
