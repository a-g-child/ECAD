# 0109: Project-local declared manufacturer parts

Status: accepted for the first headless R6 slice.

Generic electrical identity must survive real part selection. Printed numbering, pin count and drawing profiles cannot establish a safe terminal correspondence or prove compatibility. Manufacturer data may also be incomplete.

Store immutable device/connector declarations in a project-side catalogue, and independent requirements/selection state by actual device occurrence. Require a complete explicit identity map with deliberate physical spare contacts. Compare declared kind, interface, roles and exact integer ratings. Reject incompatibility; require explicit acceptance of unknowns while retaining an unverified report status. Do not infer requirements from the chosen part.

Application commands own mutations and exact inverses. Closed previews capture their original revision; reports count actual occurrences and guard current exports by revision. Project v29 stores sources and state offline. This data is separate from schematic profiles, generated reports, electrical-body v8 and library v6.

For this bounded slice, pinned occurrences require Make local and cannot repin while local part state exists. Reusable source construction rejects all part data rather than silently dropping it. This temporarily limits reuse of selected equipment, but preserves ownership and exact history until definition-local maps and adoption are designed.

Revisit when implementing reusable part instantiation/adoption, cable assemblies, connector mate checking, shared catalogues, environmental/aggregate rating models or richer part substitutions. Each needs explicit identity, revision and compatibility contracts. The desktop mapping surface follows this headless foundation; this decision does not declare R6 complete.
