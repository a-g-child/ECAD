//! Closed connection-label proposals and live identity-based membership projections.
use crate::*;
use ecad_domain::*;
use std::sync::Arc;
/// One explicit authoring operation. Placement never creates electrical terminals implicitly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionLabelEdit {
    /// Bundle a new immutable schematic body, leaving existing labels pinned.
    Profile(Arc<ConnectorProfile>),
    /// Place/edit one additional representation of an existing real device.
    Label(ConnectionLabel),
    /// Remove only this representation.
    Remove(ConnectionLabelId),
    /// Explicit creation of a real connector device independently of label placement.
    Device(Device),
}
/// Complete validated proposal at its original session revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionLabelPreview {
    revision: Revision,
    candidate: Project,
    commands: Vec<Command>,
}
impl ConnectionLabelPreview {
    /// Original revision; undo to equal values does not rebase it.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Complete candidate for review, without committing generated values.
    pub fn candidate(&self) -> &Project {
        &self.candidate
    }
    /// Commit this closed proposal through the normal document controller.
    /// # Errors
    /// A stale originating revision, invalid command or exhausted revision rejects atomically.
    pub fn commit<S: VersionedProjectStore>(
        self,
        document: &mut Document<S>,
    ) -> Result<bool, EditError> {
        document.execute_batch(self.revision, self.commands)
    }
}
/// Prepare a closed explicit operation without changing project/history/checkpoint.
/// # Errors
/// Invalid geometry, mapping, style, ownership or identity rejects coherently.
pub fn preview_connection_label(
    s: &Session,
    edit: ConnectionLabelEdit,
) -> Result<ConnectionLabelPreview, ModelError> {
    let command = match edit {
        ConnectionLabelEdit::Profile(p) => Command::InsertConnectorProfile(p),
        ConnectionLabelEdit::Label(l) => Command::ConnectionLabel {
            id: l.id,
            label: Some(l),
        },
        ConnectionLabelEdit::Remove(id) => Command::ConnectionLabel { id, label: None },
        ConnectionLabelEdit::Device(d) => Command::InsertDevice(d),
    };
    let mut candidate = s.project().clone();
    let changed = command.apply(&mut candidate)?.is_some();
    candidate.validate()?;
    Ok(ConnectionLabelPreview {
        revision: s.revision(),
        candidate,
        commands: if changed { vec![command] } else { vec![] },
    })
}
/// One contact's complete live electrical membership, including unmapped and unconnected states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionLabelContact {
    /// Stable profile-local identity.
    pub contact: ContactId,
    /// Printed profile identifier, never a lookup key for wiring.
    pub identifier: String,
    /// Real terminal observation; None explicitly means unmapped.
    pub terminal: Option<ConnectionTerminal>,
    /// Every attached end with its current conductor fields and opposite terminal.
    pub connections: Vec<ConnectionLabelAttachment>,
}
/// One real attached A/B end, without guessing a primary wire or following electrical nets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionLabelAttachment {
    /// Exact conductor identity and attached ordered end.
    pub attached: ConductorEnd,
    /// Current physical fields, wire number and cable membership.
    pub conductor: ConnectionConductor,
    /// Actual opposite terminal or a genuine free end.
    pub destination: Option<ConnectionTerminal>,
    /// Current opposite device designation and identity, independent of terminal text.
    pub destination_device: Option<ConnectionDevice>,
    /// Actual cable assembly, if bundled.
    pub cable: Option<ConnectionCable>,
}
/// A revision-bound live label projection. Drawing copies never add physical report objects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionLabelReport {
    project: ProjectId,
    revision: Revision,
    /// Stable label drawing identity.
    pub label: ConnectionLabelId,
    /// Exact presentation/mapping intent captured with these values.
    pub representation: ConnectionLabel,
    /// Exact immutable profile body for offline geometry projection.
    pub profile: Arc<ConnectorProfile>,
    /// Current real device, including its designation.
    pub device: ConnectionDevice,
    /// All contacts in profile identity order, including explicitly unmapped ones.
    pub contacts: Vec<ConnectionLabelContact>,
}
impl ConnectionLabelReport {
    /// Resolve exclusively through stable profile, occurrence, terminal and conductor identities.
    /// # Errors
    /// Missing labels or invalid document references reject; no contact is silently skipped.
    pub fn from_session(s: &Session, id: ConnectionLabelId) -> Result<Self, ModelError> {
        Self::from_report(s, id, &ConnectionReport::from_session(s))
    }
    fn from_report(
        s: &Session,
        id: ConnectionLabelId,
        report: &ConnectionReport,
    ) -> Result<Self, ModelError> {
        let p = s.project();
        let label = p
            .connection_label(id)
            .ok_or(ConnectionLabelError::MissingLabel(id))?;
        let profile = p
            .connector_profile(label.profile)
            .ok_or(ConnectionLabelError::MissingProfile(label.profile))?;
        let device = report
            .device(label.device)
            .ok_or(ModelError::MissingDevice(label.device))?
            .clone();
        let contacts = profile
            .content()
            .contacts
            .iter()
            .map(|c| {
                let terminal = label.mapping[&c.id]
                    .map(|t| report.terminal(t).expect("validated terminal").clone());
                let connections = terminal
                    .iter()
                    .flat_map(|t| &t.connections)
                    .map(|end| {
                        let conductor = report
                            .conductor(end.conductor)
                            .expect("validated attachment")
                            .clone();
                        let destination = conductor.destination(end.end).map(|t| {
                            report
                                .terminal(t)
                                .expect("validated opposite terminal")
                                .clone()
                        });
                        let destination_device = destination.as_ref().map(|t| {
                            report
                                .device(t.device)
                                .expect("validated terminal owner")
                                .clone()
                        });
                        let cable = conductor
                            .cable
                            .map(|c| report.cable(c).expect("validated cable").clone());
                        ConnectionLabelAttachment {
                            attached: *end,
                            conductor,
                            destination,
                            destination_device,
                            cable,
                        }
                    })
                    .collect();
                ConnectionLabelContact {
                    contact: c.id,
                    identifier: c.identifier.clone(),
                    terminal,
                    connections,
                }
            })
            .collect();
        Ok(Self {
            project: p.id(),
            revision: s.revision(),
            label: id,
            representation: label.clone(),
            profile: profile.clone(),
            device,
            contacts,
        })
    }
    /// Captured revision, separate from persisted engineering intent.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Current-value outputs must reject stale reports, including after undo and reopen.
    pub fn is_current(&self, s: &Session) -> bool {
        self.project == s.project().id() && self.revision == s.revision()
    }
}

/// Capture all live labels using one shared electrical snapshot at this session revision.
/// # Errors
/// Missing or invalid profile/mapping references reject without skipping labels or contacts.
pub fn connection_label_reports(s: &Session) -> Result<Vec<ConnectionLabelReport>, ModelError> {
    if s.project().connection_labels().len() == 0 {
        return Ok(vec![]);
    }
    let report = ConnectionReport::from_session(s);
    s.project()
        .connection_labels()
        .map(|l| ConnectionLabelReport::from_report(s, l.id, &report))
        .collect()
}
