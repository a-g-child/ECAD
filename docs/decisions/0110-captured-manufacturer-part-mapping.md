# 0110: Captured desktop manufacturer mapping

Status: accepted for bounded R6 desktop integration.

The mapper presentation and unknown-data acknowledgement policy are superseded by [ADR 0166](0166-reference-only-part-assignment.md). Historical validation and ownership contracts remain applicable.

Generic equipment already supports immutable project-local part declarations and exact terminal maps. Desktop entry must preserve those identities, generic requirements, accepted unknowns and normal document history, while retaining unfinished fields during a webview reload.

Register one unbound `project.manufacturer_parts.edit` action for Edit, command search and remapping. Capture current real devices, exact catalogue revisions, a fresh declaration reference and a bounded pool of independent part-local contact IDs. The desktop form separates immutable source declarations, independent real-device requirements and explicit physical-contact mappings. New declarations start without contacts; adding physical contacts never creates electrical terminals. Existing catalogue bodies are read-only. Selecting a source never fills requirements or matches terminals by labels/count.

Retain raw drafts outside the project, invalidating any old proposal before validation. Snapshot recovery restores exact unfinished strings, including invalid numeric input, and requires a fresh preview. A shared serial preview queue orders draft updates; commit drains it and invokes the core dispatcher with the closed application preview and original context. Unknowns remain visible, require explicit acknowledgement and never override hard mismatches. Device-only BOM observations remain read-only.

A retained review participates in native dirty/close/chooser guards, project tool exclusion and the shared monotonic input stream. Cancel releases only the matching review. Opening another editor, undo, save and project replacement cannot bypass it. Source-owned devices are visible but require Make local before editing; this slice does not automate detachment or reusable-part adoption.

The new transport family also extracts controller request guards into a cohesive module, reducing the controller below its previous size instead of extending its large routing method with another inline guard family.

Revisit for catalogue copying/import/publication, bulk selection, cable parts, reusable instantiation/adoption and desktop BOM file export. This remains a bounded device/connector authoring surface, not a hosted catalogue, automatic matching service or engineering certification.
