//! Shared registered actions for the reusable manufacturer catalogue.
use crate::*;
/// Host-owned manufacturer catalogue operation; publication is outside project undo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManufacturerLibraryOperation {
    /// Open the catalogue.
    Browse,
    /// Open the interactive symbol/part mapping window.
    MapSymbol,
    /// Save a validated reusable structural map and explicit defaults.
    SaveMapping,
    /// Publish a complete new immutable revision.
    Publish,
    /// Hide or restore a lineage without deleting history.
    Visibility,
    /// Explicitly reload the observed store.
    Reload,
    /// Bundle an exact selected revision into the project without assigning it.
    Import,
}
impl ManufacturerLibraryOperation {
    /// Stable registry identity.
    pub fn action(self) -> &'static str {
        match self {
            Self::MapSymbol => "library.manufacturer_parts.map_symbol",
            Self::SaveMapping => "library.manufacturer_parts.save_mapping",
            Self::Browse => "library.manufacturer_parts.open",
            Self::Publish => "library.manufacturer_parts.publish",
            Self::Visibility => "library.manufacturer_parts.visibility",
            Self::Reload => "library.manufacturer_parts.reload",
            Self::Import => "library.manufacturer_parts.import",
        }
    }
}
pub(crate) fn register(registry: &mut ActionRegistry) {
    use ManufacturerLibraryOperation::*;
    for (op, label) in [
        (MapSymbol, "Map symbol to manufacturer part"),
        (SaveMapping, "Save symbol manufacturer mapping"),
        (Browse, "Manufacturer parts library"),
        (Publish, "Publish manufacturer part revision"),
        (Visibility, "Hide or restore manufacturer part"),
        (Reload, "Reload manufacturer parts library"),
        (Import, "Add manufacturer part to project"),
    ] {
        registry
            .register(ActionDefinition {
                id: ActionId::new(op.action()).expect("registered"),
                label: label.into(),
                category: "Manufacturer parts library".into(),
                description: label.into(),
                search_terms: vec!["catalogue".into(), "manufacturer".into(), "parts".into()],
                scope: BindingScope::Application,
                handler: ActionHandler::ManufacturerLibrary(op),
                repeat: ActionRepeat::Ignore,
                defaults: DefaultBindings::Unbound,
            })
            .expect("unique manufacturer library action");
    }
}
