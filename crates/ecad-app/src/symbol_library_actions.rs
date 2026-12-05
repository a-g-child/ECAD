//! Central symbol-catalogue action metadata; IO is owned by the host publication service.
use crate::*;
/// A catalogue operation, separate from project edits and definition-local drawing commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolLibraryOperation {
    /// Open the searchable browser.
    Browse,
    /// Reload an observed catalogue.
    Reload,
    /// Create/rename/reparent a category.
    Category,
    /// Remove an empty category.
    RemoveCategory,
    /// Edit category membership, description and tags.
    Metadata,
    /// Recommend a selected exact revision.
    Recommend,
    /// Permanently delete a catalogue definition after confirmation.
    Remove,
    /// Restore a soft-removed definition.
    Restore,
    /// Publish the current complete draft outside project undo.
    Publish,
    /// Import an exact project-bundled revision.
    Import,
    /// Open an exact revision in the main editor.
    Edit,
    /// Start a fresh definition draft.
    New,
    /// Copy a selected body under fresh definition/pin identities.
    Duplicate,
    /// Review placement of an exact selected body.
    Place,
}
impl SymbolLibraryOperation {
    /// Stable registered action identity.
    pub fn action(self) -> &'static str {
        match self {
            Self::Browse => "library.symbols.open",
            Self::Reload => "library.symbols.reload",
            Self::Category => "library.symbols.category",
            Self::RemoveCategory => "library.symbols.category_remove",
            Self::Metadata => "library.symbols.metadata",
            Self::Recommend => "library.symbols.recommend",
            Self::Remove => "library.symbols.remove",
            Self::Restore => "library.symbols.restore",
            Self::Publish => "symbol.library.publish",
            Self::Import => "library.symbols.import",
            Self::Edit => "library.symbols.edit",
            Self::New => "library.symbols.new",
            Self::Duplicate => "library.symbols.duplicate",
            Self::Place => "library.symbols.place",
        }
    }
}
pub(crate) fn register(registry: &mut ActionRegistry) {
    use SymbolLibraryOperation::*;
    for (op, label) in [
        (Browse, "Symbol library"),
        (Reload, "Reload symbol library"),
        (Category, "Save symbol category"),
        (RemoveCategory, "Remove empty symbol category"),
        (Metadata, "Save symbol details"),
        (Recommend, "Recommend symbol revision"),
        (Remove, "Delete symbol from library"),
        (Restore, "Restore symbol"),
        (Publish, "Save symbol revision to library"),
        (Import, "Add project symbol to library"),
        (Edit, "Edit selected symbol revision"),
        (New, "New library symbol"),
        (Duplicate, "Duplicate library symbol"),
        (Place, "Place library symbol"),
    ] {
        registry
            .register(ActionDefinition {
                id: ActionId::new(op.action()).expect("action"),
                label: label.into(),
                category: "Symbols".into(),
                description: label.into(),
                search_terms: vec![],
                scope: BindingScope::Application,
                handler: ActionHandler::SymbolLibrary(op),
                repeat: ActionRepeat::Ignore,
                defaults: DefaultBindings::Unbound,
            })
            .expect("unique symbol library action");
    }
}
