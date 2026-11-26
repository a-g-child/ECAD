# 0113: Reusable electrical part state

Status: accepted for headless instantiation and explicit revision adoption.

## Decision

Electrical subsystem revisions may bundle immutable device/connector and cable declarations plus independent requirements and selections. Materialization remaps real device, terminal, cable and conductor identities through the existing total occurrence maps. Exact manufacturer revision references and part-local contact/core identities stay unchanged, including explicit spare device contacts, actual spare conductors, complete construction declarations and unknown acknowledgements. No matching by printed labels, catalogue text, order or geometry occurs.

Part state is source-owned while pinned. Binding compares exact remapped state, including absence, for every owned device and cable. Normal setters still require Make local. Local ancestry remains historical; repinning requires exact source state. Electrical source bodies still reject drawing-bearing content, project wire numbers and nested reusable definitions.

Instantiation bundles source catalogues before setting states and binding, using normal reversible commands. Adoption builds one candidate, removes only the old occurrence's states, materializes the target electrical content, installs its catalogues and mapped states, then validates and binds. Surviving real IDs and occurrence parameters retain their existing policy. Other pins and project-owned objects remain unchanged. Review changes include both source catalogues and independent state maps, so a part-only update is observable even without topology changes.

Adoption retains previous catalogue bodies. Its localized inverse records which source bodies the operation introduced and removes precisely those after restoring the old pin. Preexisting sources are retained. Exact rollback, undo/redo and wire-number restoration use the same validated candidate path. Shared publication/recommendation changes remain outside project history and never imply adoption.

Equal part references must have equal bodies and declaration kinds across bundled electrical revisions, the active project catalogue and all revisions in a shared library. Conflicts reject before insertion/publication. Unused source bodies remain nonphysical; BOM counts only placed objects. Part contacts/cores, construction coverage and state entries participate in the existing expansion budget.

Part-bearing electrical bodies require body v9, shared libraries v7, and projects bundling these bodies v31. Strict readers reject downgraded envelopes, null/unknown data and mismatched pinned states. Projects containing only local device/cable parts retain v29/v30; earlier bodies and libraries retain their earliest compatible canonical formats. Outer loading installs part state before validating pins, without bypassing final exact ownership checks.

## Revisit

Desktop subsystem adoption/review, local-variant merge, standalone catalogue copy/import/publication, intentional part revision replacement and durable drafts remain separate work. Revisit this contract before introducing nested reusable dependencies or per-occurrence part overrides on pinned assemblies.
