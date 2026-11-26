//! Project-scoped electrical creation and physical inventory registrations.
use crate::*;
pub(crate) fn register(registry: &mut ActionRegistry) {
    for (id, label, category, description, handler) in [
        (
            "project.subsystems.update",
            "Review subsystem revision",
            "Project",
            "Compare and explicitly adopt a bundled electrical revision for one pinned occurrence",
            ActionHandler::ReviewSubsystemAdoption,
        ),
        (
            "project.cable_parts.edit",
            "Cable part mapping",
            "Project",
            "Review immutable cable parts, independent requirements and explicit actual-core mappings",
            ActionHandler::ReviewCableParts,
        ),
        (
            "project.manufacturer_parts.edit",
            "Manufacturer part mapping",
            "Project",
            "Review immutable parts, independent requirements and explicit terminal mappings",
            ActionHandler::ReviewManufacturerParts,
        ),
        (
            "project.connection_labels.edit",
            "Connection labels and profiles",
            "Project",
            "Review connector geometry, explicit terminal mappings and live connection labels",
            ActionHandler::ReviewConnectionLabels,
        ),
        (
            "project.hierarchy.edit",
            "Hierarchy overview and detail",
            "Project",
            "Place real hierarchy occurrences, cable overviews and explicit sheet links",
            ActionHandler::ReviewHierarchy,
        ),
        (
            "hierarchy.back",
            "Return from hierarchy detail",
            "Project",
            "Return to the previous hierarchy sheet",
            ActionHandler::HierarchyBack,
        ),
        (
            "reports.cable_structure.export",
            "Export cable structure CSV",
            "Reports",
            "Export real cable pair membership, screen coverage/ports and explicit bonds",
            ActionHandler::ExportCableStructure,
        ),
        (
            "project.terminal_bridges.edit",
            "Terminal bridges",
            "Project",
            "Review installed conductive connections between real terminals",
            ActionHandler::ReviewTerminalBridges,
        ),
        (
            "reports.terminal_bridges.export",
            "Export terminal bridges CSV",
            "Reports",
            "Export actual installed bridge identities, scopes and terminal memberships",
            ActionHandler::ExportTerminalBridges,
        ),
        (
            "project.junctions.create",
            "Create junction or splice",
            "Project",
            "Review a new real terminal and explicit free wire-end attachments",
            ActionHandler::CreateJunction,
        ),
        (
            "reports.devices.export",
            "Export device inventory CSV",
            "Reports",
            "Export real devices, explicit junction/splice classification and terminal identities",
            ActionHandler::ExportDeviceInventory,
        ),
    ] {
        registry
            .register(ActionDefinition {
                id: ActionId::new(id).expect("registered ID"),
                label: label.into(),
                category: category.into(),
                description: description.into(),
                search_terms: if id == "project.subsystems.update" {
                    vec![
                        "subsystem".into(),
                        "revision".into(),
                        "adoption".into(),
                        "library".into(),
                        "parts".into(),
                    ]
                } else if matches!(
                    id,
                    "project.manufacturer_parts.edit" | "project.cable_parts.edit"
                ) {
                    vec![
                        "manufacturer".into(),
                        "part".into(),
                        "BOM".into(),
                        "mapping".into(),
                    ]
                } else {
                    vec!["junction".into(), "splice".into()]
                },
                scope: BindingScope::Document,
                handler,
                repeat: ActionRepeat::Ignore,
                defaults: DefaultBindings::Unbound,
            })
            .expect("unique electrical action");
    }
}
