//! Translate routing validation into feedback suitable for the canvas and status bar.
use crate::object_caption::caption;
use ecad_app::{ConnectionError, WireJoinError};
use ecad_domain::{ModelError, ObjectRef, Project, ReuseError, RouteError};

pub(crate) fn connection(project: &Project, error: ConnectionError) -> String {
    match error {
        ConnectionError::Model(error) => model(project, error),
        ConnectionError::Endpoints => "Choose two different pins on this sheet.".into(),
        ConnectionError::ExistingConnections => {
            "These pins are already connected. Choose an existing wire or create another.".into()
        }
    }
}

pub(crate) fn join(project: &Project, error: WireJoinError) -> String {
    match error {
        WireJoinError::Connection(error) => connection(project, error),
        WireJoinError::Model(error) => model(project, error),
        WireJoinError::Invalid(reason) => reason.into(),
    }
}

pub(crate) fn model(project: &Project, error: ModelError) -> String {
    let name = |target| caption(project, target);
    match error {
        ModelError::Route(error) => route(error).into(),
        ModelError::InterfaceRequired(subsystem, terminal) => format!(
            "Expose {} on the {} interface to connect.",
            name(ObjectRef::Terminal(terminal)),
            name(ObjectRef::Subsystem(subsystem)),
        ),
        ModelError::Reuse(ReuseError::ReadOnlyInstance(subsystem)) => format!(
            "Make {} local before editing its wiring.",
            name(ObjectRef::Subsystem(subsystem)),
        ),
        ModelError::Reuse(ReuseError::UnexposedInstanceTerminal(subsystem)) => format!(
            "Use a terminal exposed on the {} interface.",
            name(ObjectRef::Subsystem(subsystem)),
        ),
        ModelError::CableEndpointMismatch(cable, wire, end) => format!(
            "End {end:?} of {} must connect to its assigned terminal on {}.",
            name(ObjectRef::Conductor(wire)),
            name(ObjectRef::Cable(cable)),
        ),
        _ => {
            let detail = error.to_string();
            if detail
                .split(|c: char| !c.is_ascii_hexdigit())
                .any(|word| word.len() == 32)
            {
                "Check the wire and its connections.".into()
            } else {
                detail
            }
        }
    }
}

pub(crate) fn route(error: RouteError) -> &'static str {
    match error {
        RouteError::LayoutRouteSetMismatch | RouteError::LayoutMismatch(_) => {
            "The affected wiring has changed. Select it again."
        }
        RouteError::ParallelClearance => {
            "Move the devices farther apart to keep separate bends for the parallel wires."
        }
        RouteError::InvalidIndexState => "Unable to read the wiring on this sheet.",
        RouteError::MissingAnchor(_) => "That connection point is no longer available.",
        RouteError::DuplicateAnchor(_) => "That connection point already exists.",
        RouteError::AnchorInUse(_) => "Disconnect the wires before removing this connection point.",
        RouteError::MissingRoute(_) => "That wire is no longer available.",
        RouteError::DuplicateRoute(_) | RouteError::RepeatedRepresentation(_) => {
            "This wire is already drawn on this sheet."
        }
        RouteError::InvalidGeometry(_) => "That edit would make an invalid wire path.",
        RouteError::AttachmentConflict(_) => "The wire ends must line up with their terminals.",
        RouteError::ConductorInUse(_) => "Resolve the drawn wire paths first.",
        RouteError::DeviceAnchored(_) => "Remove the device’s drawn connection points first.",
        RouteError::InvalidIndex(_) => "That wire section or bend is no longer available.",
        RouteError::AttachedEndpoint(_) => "Move the connection point to move this wire end.",
        RouteError::OrthogonalRequired(_) => {
            "Only horizontal and vertical wire paths support this edit."
        }
        RouteError::SegmentRequired(_) => "This section is needed to keep the wire connected.",
    }
}
