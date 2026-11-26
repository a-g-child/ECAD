//! Actual-occurrence BOM action metadata and read-only report snapshots.
use crate::*;
/// Inventory family, independently counting real devices or cable assemblies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BomKind {
    /// Real device occurrences, including unassigned generic equipment.
    Devices,
    /// Real cable assemblies, including empty cables and spare cores.
    Cables,
}
/// Explicit current-value CSV formats; never interpreted as purchasing quantities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BomExportKind {
    /// Device occurrences and exact selected part revisions.
    Devices,
    /// Cable assembly occurrences and exact selected part revisions.
    Cables,
    /// Detailed real cable-core to part-core correspondence.
    CableCores,
}
/// One immutable report observation, distinct from live project and drawing state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BomReport {
    /// Device-only observation.
    Devices(DeviceBomReport),
    /// Cable-only observation.
    Cables(CableBomReport),
}
pub(crate) fn register(registry: &mut ActionRegistry) {
    for (id, label, description, handler) in [
        (
            "reports.bom.devices",
            "Device bill of materials",
            "Show actual device occurrences, exact part revisions, quantities and unverified declarations",
            ActionHandler::Bom(BomKind::Devices),
        ),
        (
            "reports.bom.cables",
            "Cable bill of materials",
            "Show actual cable assemblies, empty cables, spare cores and exact part revision quantities",
            ActionHandler::Bom(BomKind::Cables),
        ),
        (
            "reports.bom.export_devices",
            "Export device BOM CSV",
            "Export current device occurrences and exact manufacturer part revisions",
            ActionHandler::ExportBom(BomExportKind::Devices),
        ),
        (
            "reports.bom.export_cables",
            "Export cable BOM CSV",
            "Export current cable assembly quantities without inferring purchase lengths",
            ActionHandler::ExportBom(BomExportKind::Cables),
        ),
        (
            "reports.bom.export_cores",
            "Export cable core mapping CSV",
            "Export current real cable core mappings, spares, attributes and attached or free ends",
            ActionHandler::ExportBom(BomExportKind::CableCores),
        ),
    ] {
        registry
            .register(ActionDefinition {
                id: ActionId::new(id).expect("static action"),
                label: label.into(),
                description: description.into(),
                category: "Review".into(),
                search_terms: vec![
                    "bill of materials".into(),
                    "BOM".into(),
                    "manufacturer parts".into(),
                ],
                scope: BindingScope::Document,
                repeat: ActionRepeat::Ignore,
                defaults: DefaultBindings::Unbound,
                handler,
            })
            .expect("unique static metadata");
    }
}
