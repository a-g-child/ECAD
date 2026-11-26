//! Read-only report outcomes after the common dispatcher has validated scope, input and revision.
use crate::*;
use ecad_domain::ModelError;
pub(crate) fn outcome(
    handler: ActionHandler,
    invocation: &ActionInvocation,
    session: &Session,
) -> Result<Option<ActionOutcome>, ModelError> {
    let context = &invocation.context;
    let seed = || {
        crate::physical_trace_seed(
            session.project(),
            *context.selection.first().expect("validated selection"),
        )
        .expect("validated trace seed")
    };
    let request_kind = match handler {
        ActionHandler::ExportBom(kind) => Some(ActionRequestKind::ExportBom(kind)),
        ActionHandler::ExportCableStructure => Some(ActionRequestKind::ExportCableStructure),
        ActionHandler::ExportTerminalBridges => Some(ActionRequestKind::ExportTerminalBridges),
        ActionHandler::ExportDeviceInventory => Some(ActionRequestKind::ExportDeviceInventory),
        ActionHandler::ExportPhysicalWireList => Some(ActionRequestKind::ExportPhysicalWireList),
        ActionHandler::ExportNumberedWireList => Some(ActionRequestKind::ExportNumberedWireList),
        ActionHandler::ExportWireList => Some(ActionRequestKind::ExportWireList),
        _ => None,
    };
    if let Some(kind) = request_kind {
        return Ok(Some(ActionOutcome::Request(Box::new(ActionRequest {
            action: invocation.action.clone(),
            kind,
            context: context.clone(),
            settings: None,
        }))));
    }
    Ok(Some(match handler {
        ActionHandler::Bom(BomKind::Devices) => ActionOutcome::Bom(Box::new(BomReport::Devices(
            DeviceBomReport::from_session(session)?,
        ))),
        ActionHandler::Bom(BomKind::Cables) => ActionOutcome::Bom(Box::new(BomReport::Cables(
            CableBomReport::from_session(session)?,
        ))),
        ActionHandler::ProjectDiagnostics => {
            ActionOutcome::ProjectDiagnostics(Box::new(ProjectDiagnostics::from_session(session)))
        }
        ActionHandler::ConnectionReport => {
            ActionOutcome::ConnectionReport(Box::new(ConnectionReport::from_session(session)))
        }
        ActionHandler::PhysicalTrace => {
            ActionOutcome::PhysicalTrace(Box::new(PhysicalTrace::from_session(session, seed())?))
        }
        ActionHandler::ContinuityTrace => ActionOutcome::ContinuityTrace(Box::new(
            ContinuityTrace::from_session(session, seed())?,
        )),
        _ => return Ok(None),
    }))
}
