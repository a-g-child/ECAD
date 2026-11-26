//! Typed captured report families share freshness checks and current-value CSV encoders.
use crate::{BridgeError, report_export::WireListFormat};
use ecad_app::{CableBomReport, ConnectionReport, DeviceBomReport, Session};
pub(crate) enum ExportSnapshot {
    Connections(ConnectionReport),
    Devices(DeviceBomReport),
    Cables(CableBomReport),
}
impl ExportSnapshot {
    pub(crate) fn capture(session: &Session, format: WireListFormat) -> Result<Self, BridgeError> {
        Ok(match format {
            WireListFormat::DeviceBom => Self::Devices(
                DeviceBomReport::from_session(session)
                    .map_err(|e| BridgeError::new("report", e))?,
            ),
            WireListFormat::CableBom | WireListFormat::CableCores => Self::Cables(
                CableBomReport::from_session(session).map_err(|e| BridgeError::new("report", e))?,
            ),
            _ => Self::Connections(ConnectionReport::from_session(session)),
        })
    }
    pub(crate) fn is_current(&self, session: &Session) -> bool {
        match self {
            Self::Connections(r) => r.is_current(session),
            Self::Devices(r) => r.is_current(session),
            Self::Cables(r) => r.is_current(session),
        }
    }
    pub(crate) fn encode(
        &self,
        session: &Session,
        format: WireListFormat,
    ) -> Result<String, BridgeError> {
        use ecad_adapters::*;
        let result = match (self, format) {
            (Self::Devices(r), WireListFormat::DeviceBom) => {
                encode_current_device_bom_csv(session, r)
            }
            (Self::Cables(r), WireListFormat::CableBom) => encode_current_cable_bom_csv(session, r),
            (Self::Cables(r), WireListFormat::CableCores) => {
                encode_current_cable_part_cores_csv(session, r)
            }
            (Self::Connections(r), WireListFormat::Structure) => {
                encode_current_cable_structure_csv(session, r)
            }
            (Self::Connections(r), WireListFormat::Bridges) => {
                encode_current_terminal_bridges_csv(session, r)
            }
            (Self::Connections(r), WireListFormat::Devices) => {
                encode_current_device_inventory_csv(session, r)
            }
            (Self::Connections(r), WireListFormat::Legacy) => {
                encode_current_connection_csv(session, r, ConnectionCsvKind::WireList)
            }
            (Self::Connections(r), WireListFormat::Numbered) => {
                encode_current_numbered_connection_csv(session, r, ConnectionCsvKind::WireList)
            }
            (Self::Connections(r), WireListFormat::Physical) => {
                encode_current_physical_connection_csv(session, r, ConnectionCsvKind::WireList)
            }
            _ => {
                return Err(BridgeError::new(
                    "export",
                    "Report format does not match its captured snapshot",
                ));
            }
        };
        result.map_err(|_| {
            BridgeError::new(
                "stale",
                "The project changed while choosing the export destination. Export again",
            )
        })
    }
}
