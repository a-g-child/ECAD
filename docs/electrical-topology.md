# Junctions, splices and cable structure

Status: accepted design contract, recorded by [ADR 0101](decisions/0101-explicit-junctions-and-cable-structure.md). Fixed internal links and revision-bound continuity observations are implemented headlessly ([ADR 0102](decisions/0102-fixed-internal-links-and-continuity.md)). Junction/splice classification and captured creation are now implemented ([ADR 0103](decisions/0103-reviewed-junction-and-splice-creation.md)). Installed terminal bridges are implemented ([ADR 0104](decisions/0104-installed-terminal-bridges.md)); cable pairs, continuous screens and explicit bonds are implemented ([ADR 0105](decisions/0105-cable-pairs-screens-and-bonds.md)); the [capability checklist](implementation-checklist.md) owns implementation status and the [roadmap](roadmap.md) owns delivery order.

This contract defines physical connection identity separately from drawing geometry and derived continuity. It extends the [field/numbering contract](electrical-fields-and-numbering.md), [hierarchy contract](hierarchy-and-revisions.md) and [report contract](connection-reports.md), without changing existing documents or exports.

## Meanings and identity

| Concept | Authoritative meaning | Effect on continuity |
| --- | --- | --- |
| Conductor | One physical wire/core with its existing stable ID and optional A/B terminal attachments | Joins its attached ends; A/B is identity, not direction |
| Terminal | One real connection point owned by a device occurrence | All conductor ends explicitly attached to that same terminal meet |
| Junction | An intentional common connection represented by a device classified as a junction, initially with one real terminal | Attached ends meet at that terminal; a drawn dot alone has no effect |
| Splice | A junction device explicitly classified as a physical splice | Same connection rule as a junction, with distinct physical reporting intent |
| Fixed internal link | An identified, explicit conductive relation among specified terminals of one device | Joins only those terminals, independently of their labels or artwork |
| Terminal bridge | An identified, installed conductive link among specified terminals, potentially on several devices | Joins those terminals without creating a wire/core |
| Pair | An identified group of exactly two distinct cores in one cable | Groups construction intent; never connects the cores |
| Shield | An identified continuous conductive screen covering an explicit set of cores in one cable | Its two end ports are continuous; coverage alone never connects a core |
| Wire hop | View-local treatment of an unconnected route crossing | No electrical effect |
| Continuity group | A derived connected component of declared conductive relations | An observation, not a physical wire or a persistent net identity |

Ordinary devices do not imply continuity between different terminals. Matching terminal numbers, device designations, wire numbers, core marks, symbol pins or interface labels never join anything. Hierarchical interface exposure aliases a real terminal; it creates neither a duplicate terminal nor a conductive bridge.

Junctions and splices reuse device/terminal endpoint ownership instead of adding arbitrary route vertices as conductor endpoints. Their device classification must be typed and persisted, with ordinary device as the legacy default. A junction can be generic and have no manufacturer part. Classification does not assert an installed purchased component, terminal capacity, splice process or compliance. A later multi-contact splice must declare its contact groups explicitly; classifying a device as a splice cannot short every terminal.

## Conductive links and continuity

Each fixed internal link and terminal bridge has its own stable typed identity, kind and a deduplicated set of at least two existing terminals. Implemented fixed links use device-local `InternalLinkId`; their complete project identity is `(DeviceId, InternalLinkId)`. Fixed kind is represented by the dedicated type rather than a configurable link-kind field. Duplicate input references reject rather than silently reducing the requested set. Fixed internal links belong to their device and cannot reference another device's terminals. A terminal bridge belongs to the common immediate subsystem, or project root, of its terminal owners. The initial bridge scope forbids crossing subsystem boundaries; interface-aware bridge placement needs an extension rather than bypassing exposure rules.

A bridge represents an installed continuous connection. Removing it is an explicit electrical edit. An uninstalled bridge is absent; there is initially no switch state, conditional continuity, simulation, resistance or rating model. Overlapping links may be valid, including a redundant bridge; stable link identity must survive even when removing one link does not change derived connectivity. A bridge carries no conductor wire number, core mark or invented physical area. A wired jumper is an ordinary conductor and is counted as such.

Continuity traversal uses real terminals, conductor attachments and explicit links. It also uses continuous screen ports and explicit screen bonds. It never traverses arbitrary device internals, cable overview ends, pair membership, shield coverage or drawing paths. An attached conductor end at a high-degree terminal retains its own `(ConductorId, End)` identity; attaching both ends to the same terminal retains both records. Free conductor ends remain valid drafts and do not connect to one another through absence.

Components are computed deterministically and observed at a project/session revision. Their member IDs are useful navigation targets, but a representative ID is not a durable net ID: splitting or merging can change it. Net names, signal identities, circuit potentials and electrical rule analysis require a separate contract. Nothing here automatically renumbers conductors or propagates a conductor label across a component.

## Junction and splice editing

The implemented first authoring operation creates an explicit junction/splice device and its single real terminal, then attaches zero to 128 specified existing free conductor ends through a captured review. Zero ends is an intentional draft. The desktop action is Edit → **Create junction or splice…**. Every existing route of a chosen conductor requires explicit removal approval across all views; this slice creates no anchors or symbol placement. Undo restores exact routes and free ends. Place a symbol and redraw separately after creation. Pinned wires and cable cores are unavailable in this bounded desktop flow; ordinary cable/boundary validation is never bypassed. Creating it at a coordinate does not discover or join nearby routes. Connecting to an already occupied terminal is explicit fan-out; physical terminal capacity remains unknown until a later compatibility contract supplies it.

This bounded operation does not split a physical conductor. Inserting a splice in the interior of an existing route would replace one wire with distinct physical wires and must be a separate operation. Before that operation can ship, its review must identify the retained versus new conductor IDs, A/B attachments, physical values, cable membership, core-mark conflicts, original versus new wire numbers and every affected view. A newly created conductor starts unnumbered; an old number cannot silently label both replacements. Splitting a cable core also requires an explicit cable assembly/end policy, since current cable A/B ownership cannot describe an arbitrary mid-span branch. Until that extension exists, reject the operation without changing the cable or its routes.

Deleting a junction, splice or terminal referenced by conductors, links, interfaces, symbols or routes must fail unless one captured command explicitly resolves those references. In the implemented fixed-link slice, an otherwise unreferenced device and its contained links can be removed together as one exact device body; undo restores that body, including every local link identity. Never reconnect the remaining wires implicitly or delete a physical wire because its symbol disappeared. A drawing-only delete continues to preserve electrical objects.

The Draw wire flow now supports a bounded direct join flow: compatible floating ends merge into one continuous wire; a standalone mid-span target creates a real junction and two independently identified target pieces. The A-side retains numbering/marking, and the B-side is unnumbered with no duplicated core mark. Existing junctions are reused. Allocated mid-span taps, two allocated-core merges, pinned edits, conflicting fields and unreviewed other views reject. A click captures, validates and commits the join directly; Undo restores the full prior state. See [ADR 0152](decisions/0152-explicit-wire-joins-and-junction-targets.md) and the confirmation changes in [ADR 0153](decisions/0153-direct-undoable-edits-and-explicit-precision.md).

## Pairs and cable membership

A pair has a stable cable-local typed ID (complete identity includes its CableId), one owning cable and exactly two distinct conductor IDs already belonging to that cable. Initially a core can belong to at most one pair. The pair is unordered for connectivity and canonical storage; any future polarity, colour order or twist specification needs its own field. A pair has no extra wire, terminal or A/B endpoint and makes no rating or impedance claim.

An unpaired core, empty cable and spare pair are valid drafts. A pair cannot refer to a missing, foreign or duplicated core. Transferring/releasing a member core must either explicitly remove/rebuild the affected pair in the same reviewed candidate or reject. Do not silently move the other member, dissolve the pair or recreate its ID. The same rule applies when deleting cores or adopting a source revision.

## Shields, drain wires and bonds

A shield has a stable cable-local typed ID (complete identity includes its CableId), one owning cable and a nonempty explicit set of covered conductor IDs in that cable. Overall and pair screens use the same record: coverage names actual cores rather than a live reference that silently follows changing pair membership. Several screens may cover the same cores. Nested screen-to-screen coverage and shield construction/material specifications are outside the initial contract.

Each shield exposes distinct A/B screen ports tied to the corresponding cable ends. One shield record asserts continuous screen between those ports, without claiming resistance or an equipotential safety assessment. A broken or sectional screen requires separate modeled screen sections under a later contract. No third mid-span port or automatic chassis/earth bond is inferred.

A stable, cable-local identified screen-bond record joins one screen port to one real terminal. That terminal must satisfy the corresponding cable-end device ownership or exposed-subsystem-terminal rules. Several bonds may refer to a port, preserving each identity; duplicate port/terminal bonds reject. An unbonded port is a valid draft, not proof of an error or a prescribed grounding policy. Coverage never shorts the covered conductors together or connects them to the screen.

A drain wire is an ordinary conductor with its own ID, ends, cable membership, optional wire number and physical fields. Bonding a screen to a terminal shared by a drain-wire end establishes their declared continuity. Merely calling a core “drain”, selecting a colour or drawing it beside a screen does not. The first contract does not model distributed contact along a drain wire, shield pigtail dimensions or clamp geometry. Do not create a fake conductor for the screen or count the drain twice.

Releasing/transferring/deleting a covered core requires an explicit coverage change or screen removal in the same candidate, otherwise reject. Removing a shield resolves its bonds explicitly. Changing cable overview ends revalidates screen bonds as well as core attachments. None of these structural edits changes real conductor attachments as an incidental side effect.

## Ownership, commands and revisions

Device classification, internal links, terminal bridges, pairs, shields and bonds are source-owned electrical structure when included in a reusable body. Definition-local identities map to independent placed identities in each occurrence; exact bodies remain bundled offline. Project wire numbers remain occurrence parameters and never become link, pair or shield identifiers.

A local bridge may reference an exposed pinned terminal under the same external-connection rules as a local conductor. That does not modify a pinned internal link or invent access to private terminals. The bridge's own ownership and references must be explicit. A reusable body must be self-contained: it cannot publish links or bonds pointing outside its boundary. Deleting or changing source-owned structure in a pinned occurrence requires Make local or explicit revision adoption. All new mutators use the indexed ownership checks, including compound deletion and rollback.

Adoption reviews retained/removed structure IDs, references, project parameters and affected layouts together. Do not infer compatible topology from equal names or coverage labels. Publication stays outside project undo. Make local retains ancestry; forgetting it remains separate and undoable.

Operations use application commands and the shared action dispatcher. A review captures the original session/revision, explicit target identities, complete proposed relations and required all-view layout dispositions. Commit validates the retained candidate without re-querying nearby geometry or retargeting current selection. No automatic route creation, anchor relocation or hidden reconnect is permitted. Connected route changes follow the existing all-view endpoint review rules; initially retaining geometry is allowed only when every existing route remains valid.

Validate all references, ownership, memberships and layouts before mutation. Failed or stale edits preserve the document, history, checkpoint and redo; no-ops add no history. Undo restores exact structure IDs, attachments, parameters, indexes and affected drawing geometry. Derived terminal/link/coverage indexes must be rebuildable and correct through rollback, undo/redo, load and adoption.

## Drawing and report behavior

Views place representations of real junction/splice terminals and link/screen identities. Several representations still describe one physical occurrence. Route bends and crossings remain graphical; the existing one-route-per-conductor-per-view contract remains intact. Junction dots indicate actual represented connectivity. Hops/gaps are generated only for unconnected crossings, with deterministic style/override behavior as described in [drawing workflows](drawing-workflows.md#crossings-junctions-and-wire-hops). Hops are not terminal bridges.

Wire lists keep one actual conductor and its actual A/B endpoints; fan-out does not choose a single remote destination or multiply one conductor into all reachable endpoint pairs. Terminal tables retain every attached end. Continuity expansion belongs in a separately named derived report that exposes the relation path and observation revision.

Reports now expose device classification and fixed-link membership separately. The explicit **Export device inventory CSV** action includes equipment/junction/splice classification and real terminal identities with current-value freshness checks. Installed bridge memberships and cable pair/screen/bond records now have separate explicit exports. Device inventory can list a splice once, but a part-backed BOM needs explicit part assignment and assembly rules; it cannot count a generic junction dot, shield, pair, link or drawing copy as extra purchased equipment. Existing legacy, numbered and physical CSV formats keep their fixed headers and meanings. Extended structure export requires an explicit versioned format and freshness checks before authoring that would otherwise be invisible in build documentation is considered complete.

## Implementation acceptance

| Area | Required evidence before claiming the corresponding capability |
| --- | --- |
| Junction/splice | Intentional fan-out at a real terminal; distinct classification; crossing/coincidence creates nothing; free drafts and self-loop multiplicity retained |
| Links | Ordinary device terminals stay separate; explicit internal/bridge continuity; removal with redundant paths; missing/duplicate/scope-invalid terminals reject |
| Cable structure | Pair membership never shorts cores; overlapping screens retain identities; unbonded ends valid; explicit bonds/drain ends create only declared continuity |
| Mutation | Pair/screen member transfers, cable-end changes and referenced deletion reject or resolve the complete candidate atomically; late failure restores indexes and history |
| Reuse/history | Independent repeated occurrences, pinned ownership and external connection boundaries; Make local/adoption; exact undo/redo of IDs, parameters and all affected views |
| Persistence | Strict versioned project/body/library records, deterministic ordering, old canonical fixtures, malformed/dangling/future data rejection and offline round-trip |
| Reports/UI | No invented remote endpoint or physical counts; legacy CSV unchanged; explicit structure export; stale/foreign/replayed review rejection and text/IME protection |

Cable construction uses project v26, reusable body v8 and library v6; terminal bridges use project v25, reusable body v7 and library v5; classified-device storage uses project v24, reusable body v6 and library v4; fixed links alone retain project v23/body v5/library v3; absent content retains older canonical capability choices. The initial design decision alone added no schema version. Other structures must introduce capabilities only with validated model behavior. Use the [local check profiles](testing-strategy.md#local-check-profiles) for each implementation slice and record actual platform/scale limits in the checklist.

Selected cable parts now guard membership, construction and actual nominal-area edits. Explicit source-to-real core maps compare complete pair/screen coverage without creating project groups or bonds; source references do not replace actual conductor marks/colours. Clear affected selections/requirements explicitly before incompatible changes. See the [cable-part contract](manufacturer-parts.md#cable-parts-headless-core) and [ADR 0111](decisions/0111-explicit-cable-part-core-mapping.md).

## Connectors and cable attachments

Status: first bounded implementation, 2026-11-30. Normal library symbols can
present a named real connector as one cable attachment or as detailed terminal
pins. Device/subsystem cable endpoints remain compatible with legacy projects;
new connector references narrow the actual contact group. See
[decision 0167](decisions/0167-connector-symbols-and-cable-views.md) for delivery
boundaries and persistence versions.

### Connector identity and ownership

A connector is an identified, named group of real terminals. It can be a port on
an equipment device, such as `-A1.ETH1`, or belong to a standalone connector device,
such as `-X1`. Equipment may expose several independently addressed connectors.
A port does not create another device or another BOM row. An actual separately
installed connector can be its own device and receive its own MFP assignment.

The connector owns its contact membership and connector-local reference labels;
its contacts resolve existing terminal identities owned by that device. Grouping
terminals does not duplicate them, connect them together or change existing wire
attachments. The initial physical groups do not overlap. Showing the same group
in another symbol or sheet adds a representation of its existing identity.

Connector-local references allow `ETH1/1` and `ETH2/1` without confusing the two
contacts. Current terminal numbers and publishable symbol pin labels are unique
within their existing owners. Introduce explicit connector-local namespaces and
pin groups before supporting repeated visible `1` labels on a multi-port symbol;
do not weaken existing uniqueness checks or use coordinates to disambiguate them.
Local labels remain separate from terminal, symbol-pin and MFP-contact IDs.

### Cable attachment and actual wiring

A cable has ordered ends A/B and individually identified member conductors. A
cable-end attachment names one exact connector group. The existing A/B identities
remain aligned with the corresponding conductor ends. Core terminations at an
attached end must reference contacts belonging to that connector, subject to the
existing ownership and interface-exposure rules. Existing whole-device and
subsystem endpoints remain readable; loading a legacy cable must not invent a
connector group or choose one by proximity.

A collapsed cable attachment means “this cable goes to this connector”. It does
not join the connector contacts into a common electrical node, terminate all cores
on one pin, or establish a pinout. The overview may be drawn before its core map
is complete. Attaching a cable, defining its core map and drawing its route are
separate operations with separate, clear completion states.

A cable-core map and a detailed wiring sheet edit the same real conductor-end to
terminal attachments. There is one authoritative wiring model, not an internal map
and a separate drawing-owned copy. A table/map edit updates the detailed drawing's
live data; drawing a wire to a real pin updates the map. A wire merely drawn near a
pin establishes nothing. Incompatible existing route geometry must be resolved
explicitly in the closed proposal, with exact all-view undo.

Any initially bounded single-cable-per-connector rule must be explicit in the
operation and validation. Breakout/branch assemblies need a deliberate extension,
not an unvalidated second attachment. Cable termination and plug/socket mating
are different relations: adding a connector or drawing two faces together must
not invent contact-to-contact mating or continuity.

### Automatic and custom core mapping

Automatic is the default for a fresh cable/connector mapping. Match unique,
identical cable-local core references to connector-local contact references:
wire/core `1` to pin `1`, `2` to `2`, and so on. Generic creation can explicitly
allocate those references together with stable IDs. A source cable type may
supply its own core references. Global wire numbers, IDs, row order, colours,
geometry, protocol names and MFP descriptions are not matching keys. `01` and
`1` remain distinct; missing or ambiguous references stay unresolved.

Custom wiring uses the actual cores and terminals on a detailed symbol/sheet.
**Define on a detailed sheet** creates unresolved core ends. Existing termination
and wiring tools then define their explicit correspondence, including crossovers.
Selecting the same connectors again depicts their existing cable and preserves
its current wiring. A future reusable pinout editor can present those attachments
as a separate map; it must not introduce a second authoritative wiring model.

Capture the effective links and exact source references in the proposal. Retain
actual attachments across renaming, moving or redrawing objects; editing a label
must never silently rewire a cable. Reference matching happens when preparing an
explicit new proposal, not while rendering or committing it. A later reusable
pinout definition can supply a correspondence, but applying it still resolves to
these same real conductor/terminal identities.

Calling a connector or cable Ethernet supplies no mandatory wiring scheme. A
library may offer a reusable default pinout; explicit custom wiring remains
possible. Protocol verification, mating compatibility and checked manufacturer
capabilities remain separate from geometry and reference matching.

### Connected unused and unresolved contacts

Every displayed contact must retain a meaningful connection state:

- **Connected:** actual attached conductor ends, retaining all of them when more
  than one end is attached under the existing terminal rules.
- **Intentionally unused:** explicitly declared unwired at this connector, shown
  with a no-connect indication where appropriate.
- **Unresolved:** no connection or intentional-unused declaration has been made.

An absent wire, hidden pin, undrawn route, extra MFP contact or missing map entry
is not an intentional no-connect. Existing free ends load as unresolved. Reject
contradictory external wire/bond attachments and intentional-unused declarations,
or resolve the conflict explicitly in one command. An unused external contact
makes no assertion about electrical isolation inside the equipment.

A spare cable core retains its real conductor identity. Explicit spare-core end
declarations remain later work; free core ends currently remain unresolved. Thus
a core is not deleted because it has no visible route. Completion checks account for
both all connector contacts and all member core ends, including extras. An
overview can remain usable while those details are unresolved.

### Overview and detail representations

A symbol can show a connector as one cable attachment point or expand it into
individual contact pins. Changing presentation changes neither connector nor
terminal/cable identity. A collapsed point is typed as a connector attachment,
not a real terminal to which ordinary single wires can be accidentally attached.
Symbols can show the relevant connector or contact subset while retaining all
underlying contacts for mapping and completion checks.

For example, an overview can show:

```text
-A1.ETH1 ───────── -W1 ───────── -A2.ETH1
```

A separate wiring sheet places existing representations of `-A1.ETH1`, `-W1`
and `-A2.ETH1`, exposes their real contacts/cores and shows the actual selected
pin-to-wire connections. A third sheet may show only one end or a connection
label. All views refer to the same objects. Exact-identity navigation opens their
available detail representations without requiring a single preferred sheet.
Deleting a drawing representation preserves the physical connector and cable.

### MFP library and pinout boundaries

Preserve the symbol → assigned MFP → future pinout/connection-label direction.
Symbol pins and connector groups describe generic connection intent. MFP contacts
and cable-part cores remain immutable source identities, with explicit bindings
to real terminals/conductors. Connector artwork, profile geometry and pinout
correspondence are separate reusable definitions. A map may be authored without
placing a detail drawing, and a detail drawing needs no extra hidden mapping.

Equipment keeps its existing MFP ownership. A connector port is not automatically
an independently purchased part. Per-port source associations must distinguish
interface/reference information from separately installed connector equipment,
so adding an overview or pinout never duplicates the BOM.

### Implementation and acceptance boundaries

Committed group, attachment, unused-state and wiring changes belong to validated
application commands with closed previews, captured revisions and exact rollback
and undo. Extend indexed pinned-instance ownership and reusable identity maps to
include connectors; external attachments still respect exposed-terminal rules.
Published source changes remain explicit and consuming projects stay pinned.

Version persistence deliberately when the first complete slice is implemented.
Keep storage DTOs and bridge projections separate, preserve old canonical
encodings when new data is absent, and bundle the exact connector/source/mapping
information needed offline. Do not reserve a schema number in this design text.

Acceptance must cover equipment with two identically numbered ports, standalone
connectors, fresh automatic mapping, custom crossovers, intentional unused pins
and spare ends, unresolved drafts, both cable ends, source-owned objects and
interfaces, table/drawing agreement across sheets, exact undo/redo, failed/stale
operations and offline reopen. The [roadmap](roadmap.md#connector-and-cable-views)
owns the implementation sequence. No new connector runtime feature is claimed
by this contract alone.

The simple MFP picker assigns a part only, with no Automatic/Custom controls or
contact graph. Detailed contact changes belong to a detailed symbol. Such
selection-only assignments remain Unverified and do not assert spare contacts.
Equipment-port MFP references are stored separately from the device BOM selection.
The first cable overview stroke is straight between symbol origins; authored
cable bends, multi-port artwork and reusable pinout adoption remain later work.
