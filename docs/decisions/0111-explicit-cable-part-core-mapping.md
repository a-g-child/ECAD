# 0111: Explicit cable-part core mapping

Status: accepted for the first headless cable-part slice of R6.

Cable selection must preserve actual conductor membership, spare cores, ordered attached/free ends, cable construction and screen bonds. A device-terminal map cannot describe cable cores, and selecting a catalogue body must not silently rewrite physical attributes or add missing conductors.

Use a distinct immutable `CablePart` body and typed part-local core IDs, sharing the exact manufacturer reference namespace with device/connector declarations. Separate project-side `CablePartState` maps independent electrical requirements to actual conductor IDs. Require a total bijection between every declared physical core and every actual cable member. Physical spares therefore require real free-ended project conductors; there is no unmapped-core shortcut or automatic core creation. Empty generic cables remain valid and reportable but cannot select a nonempty cable declaration.

Compare declared roles and exact millivolt/milliampere capacities against independent requirements. Nominal area remains owned by the real conductor's existing physical field; compare exact square micrometres rather than duplicating area requirements or copying source values. Source core references do not assert project physical marking/colour values. Those fields remain unchanged, and richer source identification/material declarations are future work.

A complete optional construction declaration compares mapped unordered pair groups and continuous-screen coverage multisets, including identical-coverage screen-layer multiplicity. Unknown construction remains unverified; an explicit empty declaration must agree with empty project groups. Pair/screen identities and electrical screen bonds remain project-owned. Coverage comparison does not establish per-layer identity correspondence or infer grounding. Selection never instantiates construction or bonds.

Hard incompatibilities reject. Missing data requires explicit acknowledgement and remains unverified in revision-bound cable reports. Cable membership/replacement, construction edits and nominal-area setters enforce the selection invariant before mutation. Clearing selections/requirements explicitly permits otherwise incompatible edits; ordinary application commands retain exact undo/rollback. Indexed pinned-cable ownership requires Make local, retains ancestry and prevents repinning local part state.

Project v30 adds strict cable declarations and state without changing electrical body v8 or library v6. Reusable source construction rejects cable part data, including unused sources, until explicit source-local core mapping/materialization/adoption exists. Cable reports count actual assemblies and retain free-ended spares and empty generic cables. Quantities mean assemblies, never purchase/cut lengths inferred from route geometry. Separate inventory and core-mapping CSV offer current and deliberate historical encoders.

The shared electrical command enum is now slightly above 500 lines. Its three small cable-part inverse arms remain beside the existing device-part counterparts for readable symmetry; review extraction when another command family is added, before it approaches 800 lines. New model, comparison, ownership, storage and report responsibilities live in separate cohesive modules.

Revisit for captured desktop cable-part authoring, physical marking/colour/material compatibility, source-layer identity/attributes, length-based purchasing, connector-ended cable assemblies, catalogue distribution and reusable source instantiation/adoption. This is declared-data checking, not engineering certification, sizing or derating analysis.
