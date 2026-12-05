//! Experimental disk schema and explicit conversion at the persistence boundary.

use crate::ProjectFileError;
use crate::schema_structure::{
    CableData, PortData, SubsystemData, load_cables, load_ports, load_subsystems,
};
use ecad_domain::{Conductor, Device, End, Project, ProjectId, Terminal};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub(crate) struct VersionEnvelope {
    pub(crate) schema_version: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectData {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::manufacturer_part_data::deserialize"
    )]
    pub(crate) manufacturer_parts: Option<crate::manufacturer_part_data::PartsData>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::cable_part_data::deserialize"
    )]
    pub(crate) cable_parts: Option<crate::cable_part_data::CablePartsData>,
    pub(crate) schema_version: u32,
    pub(crate) project_id: String,
    pub(crate) subsystems: Vec<SubsystemData>,
    pub(crate) devices: Vec<DeviceData>,
    pub(crate) ports: Vec<PortData>,
    pub(crate) conductors: Vec<ConductorData>,
    pub(crate) cables: Vec<CableData>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::terminal_bridge_data::deserialize_bridges"
    )]
    pub(crate) terminal_bridges: Option<Vec<crate::terminal_bridge_data::TerminalBridgeData>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LegacyProjectData {
    schema_version: u32,
    devices: Vec<FlatDeviceData>,
    conductors: Vec<ConductorData>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FlatProjectData {
    schema_version: u32,
    project_id: String,
    devices: Vec<FlatDeviceData>,
    conductors: Vec<ConductorData>,
}

impl FlatProjectData {
    pub(crate) fn upgrade(self) -> Result<Project, ProjectFileError> {
        if self.schema_version != 2 {
            return Err(ProjectFileError::UnsupportedVersion(self.schema_version));
        }
        flat_project(self.project_id, self.devices, self.conductors)
    }
}

impl LegacyProjectData {
    pub(crate) fn migrate(self, id: ProjectId) -> Result<Project, ProjectFileError> {
        if self.schema_version != 1 {
            return Err(ProjectFileError::UnsupportedVersion(self.schema_version));
        }
        flat_project(id.to_string(), self.devices, self.conductors)
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DeviceData {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) connectors: Vec<crate::connector_data::ConnectorData>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::device_kind_data::deserialize_kind"
    )]
    pub(crate) kind: Option<crate::device_kind_data::DeviceKindData>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::internal_link_data::deserialize_links"
    )]
    pub(crate) internal_links: Option<Vec<crate::internal_link_data::InternalLinkData>>,
    pub(crate) id: String,
    designation: String,
    terminals: Vec<TerminalData>,
    subsystem: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FlatDeviceData {
    id: String,
    designation: String,
    terminals: Vec<TerminalData>,
}

fn flat_project(
    project_id: String,
    devices: Vec<FlatDeviceData>,
    conductors: Vec<ConductorData>,
) -> Result<Project, ProjectFileError> {
    Project::try_from(ProjectData {
        schema_version: 3,
        manufacturer_parts: None,
        cable_parts: None,
        project_id,
        subsystems: vec![],
        ports: vec![],
        cables: vec![],
        terminal_bridges: None,
        conductors,
        devices: devices
            .into_iter()
            .map(|d| DeviceData {
                id: d.id,
                designation: d.designation,
                terminals: d.terminals,
                subsystem: None,
                connectors: vec![],
                internal_links: None,
                kind: None,
            })
            .collect(),
    })
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct TerminalData {
    id: String,
    number: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConductorData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) physical: Option<crate::conductor_physical_data::PhysicalData>,
    id: String,
    a: Option<String>,
    b: Option<String>,
}

impl From<&Project> for ProjectData {
    fn from(project: &Project) -> Self {
        let devices = project
            .devices()
            .map(|device| DeviceData {
                connectors: device.connectors().map(Into::into).collect(),
                kind: (device.kind() != ecad_domain::DeviceKind::Equipment)
                    .then(|| device.kind().into()),
                internal_links: (device.internal_links().len() != 0)
                    .then(|| device.internal_links().map(Into::into).collect()),
                id: device.id().to_string(),
                designation: device.designation().to_owned(),
                subsystem: device.subsystem().map(|id| id.to_string()),
                terminals: device
                    .terminals()
                    .map(|terminal| TerminalData {
                        id: terminal.id().to_string(),
                        number: terminal.number().to_owned(),
                    })
                    .collect(),
            })
            .collect();
        let conductors = project
            .conductors()
            .map(|conductor| ConductorData {
                physical: (!conductor.physical().is_empty()).then(|| conductor.physical().into()),
                id: conductor.id().to_string(),
                a: conductor.endpoint(End::A).map(|id| id.to_string()),
                b: conductor.endpoint(End::B).map(|id| id.to_string()),
            })
            .collect();
        Self {
            manufacturer_parts: crate::manufacturer_part_data::PartsData::encode(project),
            cable_parts: crate::cable_part_data::CablePartsData::encode(project),
            schema_version: if crate::connector_data::has_content(project) {
                11
            } else if project.cables().any(|c| !c.class().is_empty()) {
                10
            } else if crate::reusable_part_data::has_parts(project) {
                9
            } else if project.cables().any(|c| !c.structure().is_empty()) {
                8
            } else if project.terminal_bridges().len() != 0 {
                7
            } else if project
                .devices()
                .any(|d| d.kind() != ecad_domain::DeviceKind::Equipment)
            {
                6
            } else if project.devices().any(|d| d.internal_links().len() != 0) {
                5
            } else if project.conductors().any(|c| !c.physical().is_empty()) {
                4
            } else {
                3
            },
            project_id: project.id().to_string(),
            subsystems: project.subsystems().map(SubsystemData::from).collect(),
            devices,
            ports: project.ports().map(PortData::from).collect(),
            conductors,
            cables: project.cables().map(CableData::from).collect(),
            terminal_bridges: (project.terminal_bridges().len() != 0)
                .then(|| project.terminal_bridges().map(Into::into).collect()),
        }
    }
}

impl TryFrom<ProjectData> for Project {
    type Error = ProjectFileError;

    fn try_from(data: ProjectData) -> Result<Self, Self::Error> {
        if (data.schema_version < 11
            && (data.devices.iter().any(|d| !d.connectors.is_empty())
                || data.cables.iter().any(|c| c.connector_refs.is_some())))
            || ![3, 4, 5, 6, 7, 8, 9, 10, 11].contains(&data.schema_version)
            || (data.schema_version < 10 && data.cables.iter().any(|c| !c.class.is_empty()))
            || (data.schema_version < 9
                && (data.manufacturer_parts.is_some() || data.cable_parts.is_some()))
            || (data.schema_version < 8 && data.cables.iter().any(|c| c.structure.is_some()))
            || (data.schema_version < 7 && data.terminal_bridges.is_some())
            || (data.schema_version < 6 && data.devices.iter().any(|d| d.kind.is_some()))
            || (data.schema_version < 5 && data.devices.iter().any(|d| d.internal_links.is_some()))
            || (data.schema_version == 3 && data.conductors.iter().any(|c| c.physical.is_some()))
        {
            return Err(ProjectFileError::UnsupportedVersion(data.schema_version));
        }
        let mut project = Project::new(data.project_id.parse()?);
        load_subsystems(&mut project, data.subsystems)?;
        for device in data.devices {
            let terminals = device
                .terminals
                .into_iter()
                .map(|terminal| Ok(Terminal::new(terminal.id.parse()?, terminal.number)?))
                .collect::<Result<Vec<_>, ProjectFileError>>()?;
            let mut object = Device::new(device.id.parse()?, device.designation, terminals)?
                .with_connectors(
                    device
                        .connectors
                        .into_iter()
                        .map(|c| c.parse())
                        .collect::<Result<_, _>>()?,
                )?;
            if let Some(subsystem) = device.subsystem {
                object = object.in_subsystem(subsystem.parse()?);
            }
            object = object.with_kind(device.kind.map(Into::into).unwrap_or_default());
            object = object.with_internal_links(
                device
                    .internal_links
                    .unwrap_or_default()
                    .into_iter()
                    .map(ecad_domain::InternalLink::try_from)
                    .collect::<Result<Vec<_>, _>>()?,
            )?;
            project.insert_device(object)?;
        }
        load_ports(&mut project, data.ports)?;
        for conductor in data.conductors {
            let physical = conductor
                .physical
                .map(ecad_domain::ConductorPhysical::try_from)
                .transpose()?
                .unwrap_or_default();
            project.insert_conductor(
                Conductor::new(
                    conductor.id.parse()?,
                    conductor.a.map(|id| id.parse()).transpose()?,
                    conductor.b.map(|id| id.parse()).transpose()?,
                )
                .with_physical(physical),
            )?;
        }
        load_cables(&mut project, data.cables)?;
        for bridge in data.terminal_bridges.unwrap_or_default() {
            project.insert_terminal_bridge(bridge.try_into()?)?;
        }
        if let Some(parts) = data.manufacturer_parts {
            parts.install(&mut project)?;
        }
        if let Some(parts) = data.cable_parts {
            parts.install(&mut project)?;
        }
        project.validate()?;
        Ok(project)
    }
}
