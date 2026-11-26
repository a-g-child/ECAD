# 0068 — Saved library templates in Add sheet

Status: implemented; verification is recorded in the implementation checklist.

## Problem and decision

The explorer's Add sheet dialog offered only project-bundled templates. A template saved in the local library was unavailable until the user opened its editor and explicitly added its revision to the project. New sheet drafts now return a catalogue combining project-bundled variants and saved library variants, without opening a template editor or importing anything.

Library-only options include a Library label and their exact revision identity. The picker preserves existing project option labels and excludes retained legacy layouts from new assignments. Paper/margins still come from the selected saved layout. Existing project templates remain usable when the library file is absent; invalid library reads fail visibly rather than pretending that the catalogue is empty. The existing lazy loaded-catalogue/reload contract remains in effect.

`preview_sheet_with_template` validates an optional complete immutable revision together with the sheet and optional fresh drawing view against a candidate project. The closed preview captures the body and original project revision. Apply dispatches its retained command batch through the existing sheet action, importing the body and creating the sheet/view in one exact undo transaction. It does not re-read the library. Conflicts or invalid sheets fail without partial imports. Browsing, Preview and Cancel leave project history/checkpoints untouched. Publication remains outside project undo.

## Scope and verification

This fixes new-sheet creation from the explorer and New sheet in the sheet manager. Existing-sheet settings and project-default pickers still use their existing project-bundled catalogues when opened directly. A richer shared chooser, explicit revision presentation throughout the UI, Duplicate and reviewed bulk adoption remain follow-ups in the template editor plan. No persistence format changes or automatic adoption are introduced.

Rust regression coverage exercises an unimported saved template, invalid preview, cancelled proposal, source disappearance after preview, atomic creation/import, exact undo including the new drawing view, redo and offline project save/reopen. Browser coverage follows actual save → explorer Add sheet → select library template → cancel/apply → save/undo/redo without manual import. Run full/UI/desktop gates for this slice; native Windows/Linux interaction still needs separate validation.
