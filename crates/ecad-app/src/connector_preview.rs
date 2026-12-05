//! Closed connector edits and overview cables over existing real contact identities.
use crate::{Command, Revision, Session};
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};
/// A validated connector transaction captured at one runtime revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectorPreview {
    revision: Revision,
    view: ViewId,
    commands: Vec<Command>,
}
impl ConnectorPreview {
    /// Attach explicitly picked free labels along the completed connector-to-connector cable.
    pub fn with_net_waypoints(
        mut self,
        session: &Session,
        cable: CableId,
        labels: &[LabelId],
    ) -> Result<Self, ModelError> {
        let mut candidate = self.candidate(session)?;
        let err = ModelError::NetAttachment("The global label must lie on the completed cable");
        let link = candidate
            .symbol_cable_link(self.view, cable)
            .ok_or_else(|| err.clone())?;
        let points = candidate.symbol_cable_points(link)?;
        // The routing tool emits orthogonal paths in integer micrometres.
        let length = |a: DrawingPoint, b: DrawingPoint| {
            u128::from(a.x.abs_diff(b.x)) + u128::from(a.y.abs_diff(b.y))
        };
        let total: u128 = points.windows(2).map(|s| length(s[0], s[1])).sum();
        for id in labels {
            let mut label = *candidate
                .global_labels()
                .get(id)
                .filter(|l| l.view == self.view)
                .ok_or_else(|| err.clone())?;
            let NetAttachment::Free(p) = label.attachment else {
                return Err(err);
            };
            let mut offset = 0;
            let mut along = None;
            for s in points.windows(2) {
                let len = length(s[0], s[1]);
                if (s[0].x == s[1].x || s[0].y == s[1].y)
                    && length(s[0], p) + length(p, s[1]) == len
                    && total > 0
                {
                    along = Some((((offset + length(s[0], p)) * 10000 + total / 2) / total) as u16);
                    break;
                }
                offset += len;
            }
            label.attachment = NetAttachment::Cable(cable, along.ok_or_else(|| err.clone())?);
            let command = Command::GlobalLabel(*id, Some(label));
            command.apply(&mut candidate)?;
            self.commands.push(command);
        }
        Ok(self)
    }
    /// Original document revision; a later edit must be reviewed again.
    pub fn revision(&self) -> Revision {
        self.revision
    }
    /// Captured drawing view.
    pub fn view(&self) -> ViewId {
        self.view
    }
    /// Commit the already validated transaction at its original revision.
    /// # Errors
    /// A stale document or invalidated command rejects the entire batch.
    pub fn commit<S: crate::VersionedProjectStore>(
        self,
        document: &mut crate::Document<S>,
    ) -> Result<bool, crate::EditError> {
        document.execute_batch(self.revision, self.commands)
    }
    /// Materialize the captured transaction for transient drawing feedback.
    /// # Errors
    /// Rejects a changed session and propagates validation failures.
    pub fn candidate(&self, session: &Session) -> Result<Project, ModelError> {
        if session.revision() != self.revision {
            return Err(ConnectorError(
                "The cable drawing changed; start the connection again".into(),
            )
            .into());
        }
        let mut candidate = session.project().clone();
        for command in &self.commands {
            command.apply(&mut candidate)?;
        }
        candidate.validate()?;
        Ok(candidate)
    }
    pub(crate) fn commands(self) -> Vec<Command> {
        self.commands
    }
    /// Validate a complete contact/group or cable transaction without changing the document.
    /// # Errors
    /// Rejects invalid topology, pinned content, missing views and dangling drawing references.
    pub(crate) fn prepare(
        session: &Session,
        view: ViewId,
        commands: Vec<Command>,
    ) -> Result<Self, ModelError> {
        if session.project().drawing().view(view).is_none() {
            return Err(DrawingError::MissingView(view).into());
        }
        let mut candidate = session.project().clone();
        for c in &commands {
            c.apply(&mut candidate)?;
        }
        candidate.validate()?;
        Ok(Self {
            revision: session.revision(),
            view,
            commands,
        })
    }
}
/// Declare a named equipment port using the selected detailed symbol's actual terminals.
/// # Errors
/// Rejects collapsed/empty symbols, overlapping groups or pinned equipment.
pub fn preview_connector_group(
    session: &Session,
    symbol: SymbolRepresentationId,
    id: ConnectorId,
    name: String,
) -> Result<ConnectorPreview, ModelError> {
    let p = session.project();
    let s = p
        .symbol_representation(symbol)
        .ok_or(SymbolError::MissingRepresentation(symbol))?;
    let body = p
        .symbol_revision(s.symbol)
        .ok_or(SymbolError::MissingRevision(s.symbol))?;
    let d = p
        .device(s.device)
        .ok_or(ModelError::MissingDevice(s.device))?;
    if body.connector_contacts().is_some() || s.pins.is_empty() {
        return Err(ConnectorError(
            "Choose a detailed symbol with terminal pins to declare an equipment port".into(),
        )
        .into());
    }
    let group = Connector {
        id,
        name,
        contacts: s
            .pins
            .iter()
            .map(|(pin, t)| {
                (
                    t.terminal,
                    body.pin(*pin).expect("validated pin").label.clone(),
                )
            })
            .collect(),
        unused: BTreeSet::new(),
        standalone: false,
        part: None,
    };
    let mut groups: Vec<_> = d.connectors().cloned().collect();
    groups.push(group);
    ConnectorPreview::prepare(
        session,
        s.view,
        vec![Command::DeviceConnectors {
            device: s.device,
            groups,
        }],
    )
}
/// Explicitly declare/clear externally unused contacts; absence remains unresolved.
/// # Errors
/// Connected contacts cannot be marked unused; the entire replacement rejects atomically.
pub fn preview_connector_unused(
    session: &Session,
    view: ViewId,
    connector: ConnectorRef,
    unused: BTreeSet<TerminalId>,
) -> Result<ConnectorPreview, ModelError> {
    let d = session
        .project()
        .device(connector.device)
        .ok_or(ModelError::MissingDevice(connector.device))?;
    if d.connector(connector.connector).is_none() {
        return Err(ConnectorError("Choose an existing connector".into()).into());
    }
    let groups = d
        .connectors()
        .cloned()
        .map(|mut c| {
            if c.id == connector.connector {
                c.unused = unused.clone();
            }
            c
        })
        .collect();
    ConnectorPreview::prepare(
        session,
        view,
        vec![Command::DeviceConnectors {
            device: connector.device,
            groups,
        }],
    )
}
/// Create a cable or depict the exact existing cable between two actual connector groups.
/// Fresh core identities and the cable identity are caller supplied, never inferred from geometry.
/// Automatic mapping matches unique exact local references. Custom leaves ends unresolved for a detailed sheet.
/// # Errors
/// Occupied/identical connectors, invalid identities and contradictory unused declarations reject.
pub fn preview_connector_cable(
    session: &Session,
    view: ViewId,
    symbols: [SymbolRepresentationId; 2],
    id: CableId,
    name: String,
    cores: Vec<ConductorId>,
    automatic: bool,
) -> Result<ConnectorPreview, ModelError> {
    let p = session.project();
    let invalid = || {
        ModelError::from(ConnectorError(
            "Choose two cable-connector symbols on the active sheet".into(),
        ))
    };
    let mut refs = Vec::new();
    for symbol in symbols {
        let s = p
            .symbol_representation(symbol)
            .filter(|s| s.view == view)
            .ok_or_else(invalid)?;
        let connector = s.connector.ok_or_else(invalid)?;
        if p.symbol_revision(s.symbol)
            .is_none_or(|b| b.connector_contacts().is_none())
        {
            return Err(invalid());
        }
        refs.push(ConnectorRef {
            device: s.device,
            connector,
        });
    }
    if refs[0] == refs[1] {
        return Err(invalid());
    }
    let attached = [p.connector_cable(refs[0]), p.connector_cable(refs[1])];
    let mut commands = Vec::new();
    let (cable,a,b)=match attached {
        [Some((a,ea)),Some((b,eb))] if a==b && ea!=eb => (a,if ea==End::A {symbols[0]} else {symbols[1]},if ea==End::A {symbols[1]} else {symbols[0]}),
        [None,None] => {
            if p.cables().any(|c|c.designation()==name) {return Err(ConnectorError("Choose a distinct cable designation".into()).into());}
            let left=p.connector(refs[0]).ok_or_else(invalid)?;
            let right=p.connector(refs[1]).ok_or_else(invalid)?;
            let labels:BTreeMap<_,_>=left.contacts.iter().chain(right.contacts.iter()).map(|(_,n)|(n.clone(),())).collect();
            if cores.len()!=labels.len() {return Err(ConnectorError("Allocate one core per distinct connector reference".into()).into());}
            for ((label,_),core) in labels.into_iter().zip(cores.iter().copied()) {
                let terminal=|g:&Connector|automatic.then(||g.contacts.iter().find(|(t,n)|**n==label && !g.unused.contains(t)).map(|(t,_)|*t)).flatten();
                let physical=ConductorPhysical {core_mark:Some(CoreMark::new(label.clone())?),..Default::default()};
                commands.push(Command::InsertConductor(Conductor::new(core,terminal(left),terminal(right)).with_physical(physical)));
            }
            let cable=Cable::new(id,name,CableEndpoint::Device(refs[0].device),CableEndpoint::Device(refs[1].device),cores)?.with_connectors([Some(refs[0]),Some(refs[1])]);
            commands.push(Command::InsertCable(cable));
            (id,symbols[0],symbols[1])
        },
        _=>return Err(ConnectorError("A selected connector already belongs to another cable; use its existing cable or disconnect it explicitly".into()).into()),
    };
    let mut link = SymbolCableLink {
        overview: false,
        label_offset: Default::default(),
        appearance: p.drawing().settings().route_creation.clone(),
        view,
        cable,
        a,
        b,
        points: vec![],
    };
    if let Some(old) = p.symbol_cable_link(view, cable) {
        link.appearance = old.appearance.clone();
        link.label_offset = old.label_offset;
        link.points = old
            .reanchored(
                p,
                [
                    p.symbol_representation(a).expect("validated").origin,
                    p.symbol_representation(b).expect("validated").origin,
                ],
            )?
            .points;
    }
    if p.symbol_cable_link(view, cable) != Some(&link) {
        commands.push(Command::SymbolCableLink {
            view,
            cable,
            link: Some(link),
        });
    }
    ConnectorPreview::prepare(session, view, commands)
}
impl ConnectorPreview {
    /// Capture an authored route for a new cable depiction; existing drawn paths remain exact.
    /// # Errors
    /// Rejects stale sessions, invalid geometry and endpoints away from the chosen symbols.
    pub fn with_cable_path(
        mut self,
        session: &Session,
        source: SymbolRepresentationId,
        points: Vec<DrawingPoint>,
    ) -> Result<Self, ModelError> {
        if session.revision() != self.revision {
            return Err(ConnectorError("The cable drawing changed; start again".into()).into());
        }
        for command in &mut self.commands {
            if let Command::SymbolCableLink {
                view,
                cable,
                link: Some(link),
            } = command
                && session.project().symbol_cable_link(*view, *cable).is_none()
            {
                link.points = if link.a == source {
                    points.clone()
                } else if link.b == source {
                    points.iter().rev().copied().collect()
                } else {
                    return Err(ConnectorError(
                        "The drawn cable source must be one of its connector symbols".into(),
                    )
                    .into());
                };
            }
        }
        self.candidate(session)?;
        Ok(self)
    }
}
