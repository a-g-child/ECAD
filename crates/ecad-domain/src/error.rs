//! Recoverable electrical-model validation failures.

use crate::{CableId, ConductorId, DeviceId, End, InterfacePortId, SubsystemId, TerminalId};
use std::{error::Error, fmt};

/// A proposed edit violates structural validity. Rejected edits leave state intact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelError {
    /// Blank or multiline net name.
    InvalidNetName,
    /// Invalid logical label attachment or conflicting membership.
    NetAttachment(&'static str),
    /// Two different nets have the same case-sensitive name.
    DuplicateNetName(String),
    /// The project file declares the same net identity twice.
    DuplicateNetId(crate::NetId),
    /// Project-wide named nets cannot be embedded in reusable subsystem definitions.
    ReusableNetsUnsupported,
    /// Invalid connector ownership, references or cable attachment.
    Connector(crate::ConnectorError),
    /// Cable part declaration compatibility failure.
    CablePart(crate::CablePartError),
    /// Manufacturer declaration, explicit map or declared compatibility failure.
    Part(crate::PartError),
    /// Invalid connector profile, real-terminal map or live representation.
    ConnectionLabel(crate::ConnectionLabelError),
    /// Invalid sheet-owned hierarchy representation or navigation.
    HierarchyDrawing(crate::HierarchyDrawingError),
    /// Invalid pair, screen coverage or explicit bond.
    CableStructure(crate::CableStructureError),
    /// Installed bridge membership, identity or scope is invalid.
    TerminalBridge(crate::TerminalBridgeError),
    /// A fixed link must contain at least two distinct terminals.
    InternalLinkTooSmall(crate::InternalLinkId),
    /// A fixed link lists a terminal more than once.
    DuplicateLinkTerminal(crate::InternalLinkId, TerminalId),
    /// A fixed link references a terminal outside its owning device.
    LinkTerminalOutsideDevice(DeviceId, TerminalId),
    /// A device-local link identity is already present.
    DuplicateInternalLink(DeviceId, crate::InternalLinkId),
    /// A device-local link does not exist.
    MissingInternalLink(DeviceId, crate::InternalLinkId),
    /// Symbol bodies, terminal mappings or owned drawing anchors are invalid.
    Symbol(crate::SymbolError),
    /// Bundled template revision identities or content conflict.
    TemplateLibrary(crate::TemplateLibraryError),
    /// Paper layout, scale or sheet references are invalid.
    Sheet(crate::SheetError),
    /// Whole-route references or geometry conflict.
    Route(crate::RouteError),
    /// Drawing units, style roles, or references are invalid.
    Drawing(crate::DrawingError),
    /// Typed property applicability, value, or access validation failed.
    Property(crate::PropertyError),
    /// Invalid physical conductor input or cable-local core mark conflict.
    ConductorPhysical(crate::ConductorPhysicalError),
    /// Reusable content, mapping, or instance immutability validation failed.
    Reuse(crate::ReuseError),
    /// A required name, designation, or terminal number contains only whitespace.
    EmptyLabel,
    /// A device identity is already present.
    DuplicateDevice(DeviceId),
    /// A terminal identity is already owned by this or another device.
    DuplicateTerminal(TerminalId),
    /// Two terminals on one device have the same displayed number.
    DuplicateTerminalNumber(String),
    /// A conductor identity is already present.
    DuplicateConductor(ConductorId),
    /// A referenced device does not exist.
    MissingDevice(DeviceId),
    /// A referenced terminal does not exist.
    MissingTerminal(TerminalId),
    /// A referenced conductor does not exist.
    MissingConductor(ConductorId),
    /// A device cannot be removed while one of its terminals is connected.
    DeviceConnected(DeviceId),
    /// A device is still referenced by an interface or cable overview.
    DeviceReferenced(DeviceId),
    /// A subsystem identity already exists.
    DuplicateSubsystem(SubsystemId),
    /// A referenced functional block does not exist.
    MissingSubsystem(SubsystemId),
    /// A parent chain repeats an occurrence.
    HierarchyCycle(SubsystemId),
    /// The provisional hierarchy resource guard would be exceeded.
    HierarchyTooDeep,
    /// Remove children, devices, ports, and referencing cable overviews first.
    SubsystemInUse(SubsystemId),
    /// An interface identity already exists.
    DuplicatePort(InterfacePortId),
    /// A referenced interface does not exist.
    MissingPort(InterfacePortId),
    /// Port names must be unique within their owning block.
    PortNameInUse(SubsystemId, String),
    /// An interface cannot expose a terminal outside its own subtree.
    TerminalOutsideSubsystem(SubsystemId, TerminalId),
    /// A connection or nested exposure requires an explicit boundary mapping.
    InterfaceRequired(SubsystemId, TerminalId),
    /// A cable identity already exists.
    DuplicateCable(CableId),
    /// A referenced cable does not exist.
    MissingCable(CableId),
    /// A core was listed more than once in one assembly.
    DuplicateCableMember(ConductorId),
    /// A conductor belongs to a cable and cannot be removed or assigned elsewhere.
    ConductorInCable(ConductorId),
    /// A core attachment does not match its ordered overview endpoint.
    CableEndpointMismatch(CableId, ConductorId, End),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NetAttachment(reason) => f.write_str(reason),
            Self::InvalidNetName => f.write_str("Enter a single-line net name"),
            Self::DuplicateNetName(name) => write!(f, "A net named {name} already exists"),
            Self::DuplicateNetId(id) => write!(f, "Duplicate net identity {id}"),
            Self::ReusableNetsUnsupported => f.write_str("Named nets belong to the project"),
            Self::Connector(e) => e.fmt(f),
            Self::InternalLinkTooSmall(id) => {
                write!(f, "internal link {id} requires at least two terminals")
            }
            Self::DuplicateLinkTerminal(id, t) => {
                write!(f, "internal link {id} repeats terminal {t}")
            }
            Self::LinkTerminalOutsideDevice(d, t) => {
                write!(f, "terminal {t} is not owned by device {d}")
            }
            Self::DuplicateInternalLink(d, id) => {
                write!(f, "internal link {id} already exists on device {d}")
            }
            Self::MissingInternalLink(d, id) => {
                write!(f, "internal link {id} does not exist on device {d}")
            }
            Self::TerminalBridge(error) => error.fmt(f),
            Self::CableStructure(error) => error.fmt(f),
            Self::HierarchyDrawing(error) => error.fmt(f),
            Self::CablePart(error) => error.fmt(f),
            Self::Part(error) => error.fmt(f),
            Self::ConnectionLabel(error) => error.fmt(f),
            Self::Symbol(error) => error.fmt(f),
            Self::TemplateLibrary(error) => error.fmt(f),
            Self::Sheet(error) => error.fmt(f),
            Self::Reuse(error) => error.fmt(f),
            Self::Property(error) => error.fmt(f),
            Self::ConductorPhysical(error) => error.fmt(f),
            Self::Drawing(error) => error.fmt(f),
            Self::Route(error) => error.fmt(f),
            Self::EmptyLabel => {
                f.write_str("required name, designation, or terminal number cannot be blank")
            }
            Self::DuplicateDevice(id) => write!(f, "device {id} already exists"),
            Self::DuplicateTerminal(id) => write!(f, "terminal {id} already exists"),
            Self::DuplicateTerminalNumber(number) => {
                write!(f, "terminal number {number} is duplicated")
            }
            Self::DuplicateConductor(id) => write!(f, "conductor {id} already exists"),
            Self::MissingDevice(id) => write!(f, "device {id} does not exist"),
            Self::MissingTerminal(id) => write!(f, "terminal {id} does not exist"),
            Self::MissingConductor(id) => write!(f, "conductor {id} does not exist"),
            Self::DeviceConnected(id) => {
                write!(f, "disconnect conductors before removing device {id}")
            }
            Self::DeviceReferenced(id) => {
                write!(
                    f,
                    "device {id} is referenced by an interface, cable or terminal bridge"
                )
            }
            Self::DuplicateSubsystem(id) => write!(f, "subsystem {id} already exists"),
            Self::MissingSubsystem(id) => write!(f, "subsystem {id} does not exist"),
            Self::HierarchyCycle(id) => write!(f, "cyclic subsystem parent chain at {id}"),
            Self::HierarchyTooDeep => {
                write!(f, "hierarchy exceeds {} levels", crate::MAX_SUBSYSTEM_DEPTH)
            }
            Self::SubsystemInUse(id) => write!(
                f,
                "subsystem {id} still contains or is referenced by objects"
            ),
            Self::DuplicatePort(id) => write!(f, "interface {id} already exists"),
            Self::MissingPort(id) => write!(f, "interface {id} does not exist"),
            Self::PortNameInUse(id, name) => {
                write!(f, "interface name {name} already exists on subsystem {id}")
            }
            Self::TerminalOutsideSubsystem(id, terminal) => {
                write!(f, "terminal {terminal} is outside subsystem {id}")
            }
            Self::InterfaceRequired(id, terminal) => write!(
                f,
                "subsystem {id} must explicitly expose terminal {terminal}"
            ),
            Self::DuplicateCable(id) => write!(f, "cable {id} already exists"),
            Self::MissingCable(id) => write!(f, "cable {id} does not exist"),
            Self::DuplicateCableMember(id) => write!(f, "conductor {id} is listed more than once"),
            Self::ConductorInCable(id) => write!(f, "conductor {id} belongs to a cable"),
            Self::CableEndpointMismatch(cable, conductor, end) => write!(
                f,
                "conductor {conductor} end {end:?} does not match cable {cable}"
            ),
        }
    }
}

impl Error for ModelError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Connector(e) => Some(e),
            Self::TerminalBridge(error) => Some(error),
            Self::CableStructure(error) => Some(error),
            Self::HierarchyDrawing(error) => Some(error),
            Self::CablePart(error) => Some(error),
            Self::Part(error) => Some(error),
            Self::ConnectionLabel(error) => Some(error),
            Self::Symbol(error) => Some(error),
            Self::TemplateLibrary(error) => Some(error),
            Self::Reuse(error) => Some(error),
            Self::Property(error) => Some(error),
            Self::ConductorPhysical(error) => Some(error),
            Self::Drawing(error) => Some(error),
            Self::Route(error) => Some(error),
            _ => None,
        }
    }
}
impl From<crate::ReuseError> for ModelError {
    fn from(error: crate::ReuseError) -> Self {
        Self::Reuse(error)
    }
}

impl From<crate::PropertyError> for ModelError {
    fn from(error: crate::PropertyError) -> Self {
        Self::Property(error)
    }
}

impl From<crate::DrawingError> for ModelError {
    fn from(error: crate::DrawingError) -> Self {
        Self::Drawing(error)
    }
}

impl From<crate::RouteError> for ModelError {
    fn from(error: crate::RouteError) -> Self {
        Self::Route(error)
    }
}

impl From<crate::SheetError> for ModelError {
    fn from(error: crate::SheetError) -> Self {
        Self::Sheet(error)
    }
}

impl From<crate::DrawingDocumentError> for ModelError {
    fn from(error: crate::DrawingDocumentError) -> Self {
        Self::Sheet(error.into())
    }
}

impl From<crate::TemplateLibraryError> for ModelError {
    fn from(error: crate::TemplateLibraryError) -> Self {
        Self::TemplateLibrary(error)
    }
}

impl From<crate::ConductorPhysicalError> for ModelError {
    fn from(error: crate::ConductorPhysicalError) -> Self {
        Self::ConductorPhysical(error)
    }
}

impl From<crate::TerminalBridgeError> for ModelError {
    fn from(e: crate::TerminalBridgeError) -> Self {
        Self::TerminalBridge(e)
    }
}

impl From<crate::CableStructureError> for ModelError {
    fn from(e: crate::CableStructureError) -> Self {
        Self::CableStructure(e)
    }
}

impl From<crate::HierarchyDrawingError> for ModelError {
    fn from(e: crate::HierarchyDrawingError) -> Self {
        Self::HierarchyDrawing(e)
    }
}

impl From<crate::ConnectionLabelError> for ModelError {
    fn from(e: crate::ConnectionLabelError) -> Self {
        Self::ConnectionLabel(e)
    }
}

impl From<crate::PartError> for ModelError {
    fn from(e: crate::PartError) -> Self {
        Self::Part(e)
    }
}

impl From<crate::CablePartError> for ModelError {
    fn from(e: crate::CablePartError) -> Self {
        Self::CablePart(e)
    }
}

impl From<crate::ConnectorError> for ModelError {
    fn from(e: crate::ConnectorError) -> Self {
        Self::Connector(e)
    }
}
