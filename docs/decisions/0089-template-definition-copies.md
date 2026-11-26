# 0089 — Template definition copies

Status: implemented; verification evidence is recorded in the capability checklist.

## Decision

The template ribbon and command registry expose Duplicate template and Save as new template, both unbound by default. Duplicate requires a clean draft because the desktop retains only one template session. It copies the entire current family into a fresh unsaved definition/session with empty history. Rename variants through the existing inspector before saving. Discarding the duplicate does not publish or import anything.

Save as new accepts clean or edited drafts and publishes their complete current content under fresh definition/revision identities. Names are copied exactly; users can edit the name before publication. Only successful publication hands the active editor to the new definition and marks the current state clean. Exact variant history, including redo, survives this handoff. Undo changes copied content within the new definition; it never retracts publication or returns the editor to the source definition. Failed storage, conflicts and validation leave the original definition, draft, history, checkpoint and published pin intact. Explicit library reload remains available for conflict recovery without discarding draft input.

Variant identities and table/cell/artwork identities are local to the copied definition/layout, so preserve them rather than remapping. Preserve semantic field bindings, formatting override intent, retained legacy status and embedded assets exactly. A fresh definition pin prevents a copied variant from being confused with the source. Copies do not create custom field schemas or map values between unrelated definitions. The application rejects source/existing-library definition identities; the bridge also checks project-bundled identities before handoff.

The explorer shows draft/saved state and expandable exact definition/publication information. Same-name saved choices include their full definition/revision/variant keys; identity ordering never means latest publication. Pending fields and gestures must complete or cancel before either action. Captured contexts, repeat protection and monotonic input handling use the existing dispatcher. A new editor epoch for Duplicate and an advanced revision for Save as new reject delayed source callbacks.

Neither action imports into the project, changes a recommendation, assigns a sheet or changes a project/default pin. Saved bodies remain append-only and projects retain their exact offline bundles. No persistence or bridge schema change is required.

## Revisit conditions

Multiple retained template sessions may allow Duplicate on dirty drafts while retaining the source separately. Future custom field schemas must define copy ownership and adoption mappings explicitly. Reviewed revision adoption remains the next R2 slice; copying is not adoption.
