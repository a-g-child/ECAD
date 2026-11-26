# 0091 — Document-default adoption and sheet-entry values

Status: implemented; current verification is recorded in the capability checklist.

## Ownership and schema

A variant declares up to 128 semantic sheet fields with stable definition-local identities, editable labels, a type, optional default and required status. The first supported types are multiline text, signed 64-bit integer strings and the exact boolean strings `true`/`false`. Numeric text is validated without conversion; spelling and whitespace survive where the type permits them. Field identities never come from labels, table/cell IDs, positions or publication order. Several cells/free-text objects can bind one field.

Explicit values live on `DrawingSheet`, keyed by definition identity and field identity. Missing overrides use the active variant's default without materializing it into the sheet. Equal-valued explicit overrides stay explicit until reset. Blank/missing required entries are allowed in unfinished sheets and are identified in the sheet-entry controls. A reviewed template adoption requires all target required values before Apply. Invalid typed values fail atomically. Values are bounded to 16384 bytes each and 1024 retained entries per sheet; a limit rejection never truncates data.

Removing a cell does not remove its field. Removing a field declaration requires resolving its remaining bindings first. Publishing or adopting a schema that removes a field preserves its old sheet values, including unmatched values from an earlier definition. Sheets expose retained unmatched values for inspection. Copies of definitions retain field-local identities under the new definition namespace; they cannot silently claim another definition's sheet values.

## Authoring and editing

The template paper inspector has Sheet fields controls for label/type/default/required status. Applying properties allocates identities only for new declarations and uses the existing captured draft/history command. Each declaration is a composite input so moving among its controls cannot race field completion. Shared variable pickers include the declared sheet fields for cells and free text; authoring previews show labelled placeholders rather than an opening project's values.

Sheets and paper exposes active entry defaults, explicit override checkboxes and multiline editors, with missing-required indicators and retained unmatched values. Preview/Apply uses the normal closed sheet command. Entry input also registers a transient captured sheet token before Preview, protecting native close/quit and file operations when the saved document is otherwise clean. Further input invalidates old proposals and rotates the lifecycle key; cancellation must match the current draft token. Failed validation keeps the input and protection in place. Legacy programmatic sheet requests that omit entry data retain existing values; an omission never clears them.

## Reviewed default and value adoption

The existing revision review also lists document defaults. Selecting a document explicitly includes every inheriting sheet, each with a target variant. Missing variant identities require a choice, even when only one variant remains. Inheritors retain `template: None` and exact inherited-variant intent; explicit sheet overrides remain pinned unless individually selected. Other documents and project creation defaults do not change. Empty documents can adopt a default without inventing sheets.

The application imports the exact body and replaces one complete assignment/value snapshot atomically. This avoids transient invalid states between changing a document default and its inheritors' paper or entry types. No-op pins preserve inheritance and redo. Undo restores old defaults, exact sheet values/override intent and imported-body membership together.

Field review defaults to matching semantic identities and target defaults. Explicit choices copy a source semantic value/default, enter a literal target value, or clear an override to use the target default. Validate types and required values before presenting an applicable proposal. Copying a renamed/replaced field retains the source value as unmatched data; never match by caption or cell position and never silently discard unmatched entries. The retained proposal contains the body, assignments and mapped strings and commits without re-reading the library. Existing replay, stale-target, lifecycle and direct-request guards remain in force.

## Persistence and boundaries

Nested template variant schema v9 carries field declarations and typed `sheet.entry:<id>` bindings. Project v20 carries schemas and optional explicit entry records. Empty/older content retains its earlier canonical envelopes. Older envelopes cannot hide new field data; duplicate values, unknown types/keys, unresolved bindings and incompatible values reject instead of normalizing away data. The standalone library envelope remains v1, with immutable nested bodies. The reader also accepts the already emitted v8 text-format variant envelope.

Project, library and bridge DTOs remain separate. Exact identities and values cross the bridge as strings. Publication stays outside project undo; defaults/adoption never publish or follow recommendations implicitly. Recovery, library distribution, standards provenance and print/PDF required-field preflight remain separate features. Cross-definition adoption, richer field types, formulas and explicit historical-value deletion need separate contracts; the current revision review stays within one definition.

The bridge `dto.rs` exceeds the 800-line review threshold. It retains the single declarative request enum and response envelope so protocol exhaustiveness remains visible; behavior and field projections live in separate modules. Review this exception when the next request family is added, and extract that family into a typed nested request rather than splitting individual enum variants mechanically.
