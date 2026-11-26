//! Registered reusable cable catalogue operations; publication stays outside project undo.
use crate::*;
/// One host-owned operation on the independent generic cable library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CableLibraryOperation {
    /// Open the explorer.
    Browse,
    /// Begin an unsaved cable type.
    New,
    /// Start an independent type from a selected save.
    Duplicate,
    /// Explicitly advance the authored revision.
    Revise,
    /// Replace the current working copy without advancing its revision.
    Save,
    /// Create, rename or reparent a user category.
    Category,
    /// Remove only an empty category.
    RemoveCategory,
    /// Hide a definition while preserving all revisions.
    Remove,
    /// Restore a hidden definition.
    Restore,
    /// Explicitly reload observed storage.
    Reload,
    /// Copy name/core count into a new project cable review.
    Use,
}
impl CableLibraryOperation {
    /// Shared action identity used by menu, palette and explorer controls.
    pub fn action(self) -> &'static str {
        match self {
            Self::Browse => "library.cables.open",
            Self::Duplicate => "library.cables.duplicate",
            Self::Revise => "library.cables.revise",
            Self::New => "library.cables.new",
            Self::Save => "library.cables.save",
            Self::Category => "library.cables.category",
            Self::RemoveCategory => "library.cables.category_remove",
            Self::Remove => "library.cables.remove",
            Self::Restore => "library.cables.restore",
            Self::Reload => "library.cables.reload",
            Self::Use => "library.cables.use",
        }
    }
}
pub(crate) fn register(registry: &mut ActionRegistry) {
    use CableLibraryOperation::*;
    for (op, label) in [
        (Browse, "Cable library"),
        (New, "New library cable"),
        (Save, "Save cable to library"),
        (Duplicate, "Duplicate cable type"),
        (Revise, "New cable revision"),
        (Category, "Save cable category"),
        (RemoveCategory, "Remove empty cable category"),
        (Remove, "Remove cable type"),
        (Restore, "Restore cable type"),
        (Reload, "Reload cable library"),
        (Use, "Create cable from library type"),
    ] {
        registry
            .register(ActionDefinition {
                id: ActionId::new(op.action()).expect("registered"),
                label: label.into(),
                category: "Cable library".into(),
                description: label.into(),
                search_terms: vec!["cores".into(), "tags".into(), "categories".into()],
                scope: BindingScope::Application,
                handler: ActionHandler::CableLibrary(op),
                repeat: ActionRepeat::Ignore,
                defaults: DefaultBindings::Unbound,
            })
            .expect("unique cable action");
    }
}
