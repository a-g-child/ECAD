//! Strict v13 assignments and optional v14 pictures; normalize older fields only during loading.
use crate::{
    ProjectFileError,
    schema_documents::{TemplateData, TemplatedDocumentData},
    schema_project_templates::{DefaultsData, KindData, RoleSheetData},
    schema_sheets::{PaperData, PlacementData},
    schema_template_bundles::BundledProjectData,
    template_library_json::RevisionData,
};
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AssignedSheetData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    entries: Option<Vec<crate::sheet_field_data::EntryData>>,
    id: String,
    number: String,
    title: String,
    kind: KindData,
    template: Option<TemplateData>,
    inherited_variant: Option<String>,
    paper: PaperData,
    placement: Option<PlacementData>,
}
impl From<&DrawingSheet> for AssignedSheetData {
    fn from(sheet: &DrawingSheet) -> Self {
        let s = RoleSheetData::from(sheet);
        Self {
            entries: (!sheet.entries.is_empty())
                .then(|| sheet.entries.iter().map(Into::into).collect()),
            id: s.id,
            number: s.number,
            title: s.title,
            kind: s.kind,
            template: s.template,
            inherited_variant: sheet.inherited_variant.map(|id| id.to_string()),
            paper: s.paper,
            placement: s.placement,
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AssignedProjectData {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::cable_part_data::deserialize"
    )]
    cable_parts: Option<crate::cable_part_data::CablePartsData>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::manufacturer_part_data::deserialize"
    )]
    manufacturer_parts: Option<crate::manufacturer_part_data::PartsData>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::connection_label_data::deserialize"
    )]
    connection_labels: Option<crate::connection_label_data::LabelsData>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::hierarchy_data::deserialize"
    )]
    hierarchy: Option<Vec<crate::hierarchy_data::HierarchyData>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wire_numbers: Option<Vec<WireNumberData>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    symbols: Option<crate::symbol_data::SymbolsData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pictures: Option<crate::drawing_picture_data::PicturesData>,
    schema_version: u32,
    project_id: String,
    metadata: crate::schema_metadata::MetadataData,
    template_defaults: DefaultsData,
    drawing_documents: Vec<TemplatedDocumentData>,
    sheets: Vec<AssignedSheetData>,
    subsystems: Vec<crate::schema_structure::SubsystemData>,
    devices: Vec<crate::schema::DeviceData>,
    ports: Vec<crate::schema_structure::PortData>,
    conductors: Vec<crate::schema::ConductorData>,
    cables: Vec<crate::schema_structure::CableData>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::terminal_bridge_data::deserialize_bridges"
    )]
    pub(crate) terminal_bridges: Option<Vec<crate::terminal_bridge_data::TerminalBridgeData>>,
    definitions: Vec<crate::schema_definition::DefinitionData>,
    instances: Vec<crate::schema_reuse::InstanceData>,
    local_origins: Vec<crate::schema_reuse::InstanceData>,
    drawing: crate::schema_routes::RoutedDrawingData,
    template_revisions: Vec<RevisionData>,
}
impl From<&Project> for AssignedProjectData {
    fn from(project: &Project) -> Self {
        let b = BundledProjectData::from(project);
        let mut sheets: Vec<_> = project
            .sheets()
            .iter()
            .map(AssignedSheetData::from)
            .collect();
        sheets.sort_by(|a, b| a.id.cmp(&b.id));
        let symbols =
            project.symbol_revisions().len() > 0 || project.symbol_representations().len() > 0;
        Self {
            wire_numbers: project.wire_numbers().next().map(|_| {
                project
                    .wire_numbers()
                    .map(|(id, number)| WireNumberData {
                        conductor: id.to_string(),
                        number: number.to_owned(),
                    })
                    .collect()
            }),
            symbols: symbols.then(|| project.into()),
            pictures: (project.drawing().pictures().len() > 0).then(|| project.drawing().into()),
            hierarchy: (!project.hierarchy_drawings().is_empty())
                .then(|| crate::hierarchy_data::encode(project)),
            connection_labels: crate::connection_label_data::LabelsData::encode(project),
            cable_parts: crate::cable_part_data::CablePartsData::encode(project),
            manufacturer_parts: crate::manufacturer_part_data::PartsData::encode(project),
            schema_version: if project.drawing().polylines().any(|p| p.ellipse) {
                33
            } else if project.cables().any(|c| !c.class().is_empty())
                || project
                    .definitions()
                    .any(|d| d.content().cables().any(|c| !c.class().is_empty()))
            {
                32
            } else if project
                .definitions()
                .any(|r| crate::reusable_part_data::has_parts(r.content()))
            {
                31
            } else if project.cable_parts().len() > 0 || project.cable_part_states().len() > 0 {
                30
            } else if project.manufacturer_parts().len() > 0
                || project.device_part_states().len() > 0
            {
                29
            } else if project.connector_profiles().len() > 0
                || project.connection_labels().len() > 0
            {
                28
            } else if !project.hierarchy_drawings().is_empty() {
                27
            } else if crate::cable_structure_data::project_has_structure(project) {
                26
            } else if crate::terminal_bridge_data::project_has_bridges(project) {
                25
            } else if crate::device_kind_data::project_has_kinds(project) {
                24
            } else if crate::internal_link_data::project_has_links(project) {
                23
            } else if crate::conductor_physical_data::project_has_physical(project) {
                22
            } else if project.wire_numbers().next().is_some() {
                21
            } else if project.sheets().iter().any(|s| !s.entries.is_empty())
                || project
                    .template_revisions()
                    .any(|r| r.variants().any(|v| !v.layout().fields().is_empty()))
            {
                20
            } else if project
                .symbol_revisions()
                .any(crate::symbol_data::has_pin_graphics)
            {
                19
            } else if project
                .symbol_revisions()
                .any(crate::symbol_data::has_rich_artwork)
            {
                18
            } else if symbols {
                17
            } else if crate::text_format_data::project_has_text_format(project) {
                16
            } else if project
                .drawing()
                .pictures()
                .any(|p| p.picture.asset.format() != PictureFormat::Png)
            {
                15
            } else if project.drawing().pictures().len() > 0 {
                14
            } else {
                13
            },
            project_id: b.project_id,
            metadata: b.metadata,
            template_defaults: b.template_defaults,
            drawing_documents: b.drawing_documents,
            sheets,
            subsystems: b.subsystems,
            devices: b.devices,
            ports: b.ports,
            conductors: b.conductors,
            cables: b.cables,
            terminal_bridges: b.terminal_bridges,
            definitions: b.definitions,
            instances: b.instances,
            local_origins: b.local_origins,
            drawing: b.drawing,
            template_revisions: b.template_revisions,
        }
    }
}
impl TryFrom<AssignedProjectData> for Project {
    type Error = ProjectFileError;
    fn try_from(mut b: AssignedProjectData) -> Result<Self, Self::Error> {
        if ![
            13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33,
        ]
        .contains(&b.schema_version)
            || (b.schema_version < 21 && b.wire_numbers.is_some())
            || (b.schema_version == 21 && b.wire_numbers.is_none())
            || (b.schema_version < 20 && ((b.schema_version >= 17) != b.symbols.is_some()))
            || (b.schema_version < 20 && b.sheets.iter().any(|s| s.entries.is_some()))
            || (b.schema_version == 13 && b.pictures.is_some())
            || ([14, 15].contains(&b.schema_version) && b.pictures.is_none())
        {
            return Err(ProjectFileError::UnsupportedVersion(b.schema_version));
        }
        let defaults = DrawingTemplateDefaults {
            schematic: std::mem::replace(
                &mut b.template_defaults.schematic,
                TemplateData::StandardV1,
            )
            .into(),
            cover: std::mem::replace(&mut b.template_defaults.cover, TemplateData::StandardV1)
                .into(),
            drawing_list: std::mem::replace(
                &mut b.template_defaults.drawing_list,
                TemplateData::StandardV1,
            )
            .into(),
        };
        let mut documents = Vec::new();
        for d in &mut b.drawing_documents {
            documents.push((
                d.id.parse::<DrawingDocumentId>()?,
                SheetTemplate::from(std::mem::replace(
                    &mut d.default_template,
                    TemplateData::StandardV1,
                )),
            ));
        }
        let mut assignments = Vec::new();
        let sheets = b
            .sheets
            .into_iter()
            .map(|s| {
                let choice = s.template.map(SheetTemplate::from);
                assignments.push((s.id.clone(), choice, s.inherited_variant, s.entries));
                RoleSheetData {
                    id: s.id,
                    number: s.number,
                    title: s.title,
                    kind: s.kind,
                    template: None,
                    paper: s.paper,
                    placement: s.placement,
                }
            })
            .collect();
        let instances = std::mem::take(&mut b.instances);
        let mut project = Project::try_from(BundledProjectData {
            schema_version: 12,
            project_id: b.project_id,
            metadata: b.metadata,
            template_defaults: b.template_defaults,
            drawing_documents: b.drawing_documents,
            sheets,
            subsystems: b.subsystems,
            devices: b.devices,
            ports: b.ports,
            conductors: b.conductors,
            cables: b.cables,
            terminal_bridges: b.terminal_bridges,
            definitions: b.definitions,
            instances: b.instances,
            local_origins: b.local_origins,
            drawing: b.drawing,
            template_revisions: b.template_revisions,
        })?;
        let mut value = project.template_assignments();
        value.defaults = defaults;
        value.documents = documents;
        for (id, template, variant, entries) in assignments {
            let id = id.parse::<SheetId>()?;
            let row = value
                .sheets
                .iter_mut()
                .find(|row| row.sheet == id)
                .expect("validated sheet");
            for entry in entries.unwrap_or_default() {
                let key = SheetFieldRef {
                    definition: entry.definition.parse()?,
                    field: entry.field.parse()?,
                };
                if row.entries.insert(key, entry.value).is_some() {
                    return Err(
                        ModelError::from(SheetError::Fields(SheetFieldError::Schema)).into(),
                    );
                }
            }
            row.template = template;
            row.inherited_variant = variant.map(|v| v.parse()).transpose()?;
        }
        project.replace_template_assignments(value)?;
        if let Some(pictures) = b.pictures {
            pictures.install(&mut project, b.schema_version >= 15)?;
        }
        if let Some(symbols) = b.symbols {
            symbols.install(&mut project, b.schema_version)?;
        }
        let mut seen = std::collections::BTreeSet::new();
        for number in b.wire_numbers.unwrap_or_default() {
            let id = number.conductor.parse()?;
            if !seen.insert(id) {
                return Err(ModelError::DuplicateConductor(id).into());
            }
            project.set_wire_number(id, Some(number.number))?;
        }
        if let Some(rows) = b.hierarchy {
            crate::hierarchy_data::install(&mut project, rows)?;
        }
        if let Some(rows) = b.connection_labels {
            rows.install(&mut project)?;
        }
        if let Some(parts) = b.manufacturer_parts {
            parts.install(&mut project)?;
        }
        if let Some(parts) = b.cable_parts {
            parts.install(&mut project)?;
        }
        crate::schema_reuse::install_instances(&mut project, instances)?;
        project.validate()?;
        Ok(project)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireNumberData {
    conductor: String,
    number: String,
}
