//! Project v5 adds drawing content while preserving the v4 electrical layout.

use crate::{
    ProjectFileError,
    schema::{ConductorData, DeviceData},
    schema_definition::DefinitionData,
    schema_drawing::DrawingData,
    schema_reuse::{InstanceData, ReusableProjectData},
    schema_structure::{CableData, PortData, SubsystemData},
};
use ecad_domain::Project;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StyledProjectData<D = DrawingData> {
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
    pub(crate) definitions: Vec<DefinitionData>,
    pub(crate) instances: Vec<InstanceData>,
    pub(crate) local_origins: Vec<InstanceData>,
    pub(crate) drawing: D,
}
pub(crate) type RoutedProjectData = StyledProjectData<crate::schema_routes::RoutedDrawingData>;
impl From<&Project> for RoutedProjectData {
    fn from(project: &Project) -> Self {
        let base = ReusableProjectData::from(project);
        Self {
            schema_version: 6,
            project_id: base.project_id,
            subsystems: base.subsystems,
            devices: base.devices,
            ports: base.ports,
            conductors: base.conductors,
            cables: base.cables,
            terminal_bridges: base.terminal_bridges,
            definitions: base.definitions,
            instances: base.instances,
            local_origins: base.local_origins,
            drawing: project.drawing().into(),
        }
    }
}
impl<D: TryInto<ecad_domain::DrawingDocument, Error = ProjectFileError>> StyledProjectData<D> {
    fn load(self, expected: u32) -> Result<Project, ProjectFileError> {
        let data = self;
        if data.schema_version != expected {
            return Err(ProjectFileError::UnsupportedVersion(data.schema_version));
        }
        let mut project = Project::try_from(ReusableProjectData {
            schema_version: 4,
            project_id: data.project_id,
            subsystems: data.subsystems,
            devices: data.devices,
            ports: data.ports,
            conductors: data.conductors,
            cables: data.cables,
            terminal_bridges: data.terminal_bridges,
            definitions: data.definitions,
            instances: data.instances,
            local_origins: data.local_origins,
        })?;
        project.replace_drawing(data.drawing.try_into()?)?;
        project.validate()?;
        Ok(project)
    }
}
impl TryFrom<StyledProjectData> for Project {
    type Error = ProjectFileError;
    fn try_from(data: StyledProjectData) -> Result<Self, Self::Error> {
        data.load(5)
    }
}
impl TryFrom<RoutedProjectData> for Project {
    type Error = ProjectFileError;
    fn try_from(data: RoutedProjectData) -> Result<Self, Self::Error> {
        data.load(6)
    }
}
