//! Structured draft categories preserve every free end while counting physical objects once.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;
fn t(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
fn c(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(700).unwrap());
    p.insert_device(
        Device::new(
            DeviceId::new(1).unwrap(),
            "-X1",
            (1..=3).map(|id| Terminal::new(t(id), id.to_string()).unwrap()),
        )
        .unwrap(),
    )
    .unwrap();
    p.insert_device(
        Device::new(
            DeviceId::new(2).unwrap(),
            "-X2",
            [Terminal::new(t(4), "1").unwrap()],
        )
        .unwrap(),
    )
    .unwrap();
    for (id, a, b) in [
        (1, Some(t(1)), None),
        (2, None, None),
        (3, None, None),
        (4, Some(t(3)), Some(t(3))),
    ] {
        p.insert_conductor(Conductor::new(c(id), a, b)).unwrap();
    }
    for (id, members) in [(10, vec![c(1), c(2)]), (20, vec![])] {
        p.insert_cable(
            Cable::new(
                CableId::new(id).unwrap(),
                format!("-Cable {id} α"),
                CableEndpoint::Device(DeviceId::new(1).unwrap()),
                CableEndpoint::Device(DeviceId::new(2).unwrap()),
                members,
            )
            .unwrap(),
        )
        .unwrap();
    }
    for id in 1..=2 {
        let view = ViewId::new(id).unwrap();
        p.insert_drawing_view(DrawingView {
            id: view,
            name: format!("View {id}"),
            overrides: Default::default(),
        })
        .unwrap();
        let anchor = AnchorId::new(id).unwrap();
        p.insert_terminal_anchor(TerminalAnchor {
            label_offset: Default::default(),
            id: anchor,
            view,
            terminal: t(1),
            position: DrawingPoint { x: 0, y: 0 },
        })
        .unwrap();
        p.insert_drawing_route(DrawingRoute {
            id: RouteId::new(id).unwrap(),
            view,
            conductor: c(1),
            anchors: [Some(anchor), None],
            points: vec![DrawingPoint { x: 0, y: 0 }, DrawingPoint { x: 10000, y: 0 }],
            mode: RouteMode::Orthogonal,
            appearance: Default::default(),
        })
        .unwrap();
    }
    p
}
#[test]
fn kinds_counts_membership_and_end_identity_are_read_only_and_independent_of_drawings() {
    let session = Session::new(fixture());
    let before = session.project().clone();
    let revision = session.revision();
    let dirty = session.is_dirty();
    let report = ProjectDiagnostics::from_session(&session);
    assert_eq!(report.drafts.len(), 6);
    assert_eq!(
        report
            .drafts
            .iter()
            .filter(|d| d.kind == DraftDiagnosticKind::UnconnectedTerminal)
            .map(|d| d.target)
            .collect::<Vec<_>>(),
        [ObjectRef::Terminal(t(2)), ObjectRef::Terminal(t(4))]
    );
    let end = report
        .drafts
        .iter()
        .find(|d| d.target == ObjectRef::Conductor(c(1)))
        .unwrap();
    assert_eq!(end.kind, DraftDiagnosticKind::FreeConductorEnd);
    assert_eq!(end.end, Some(End::B));
    assert_eq!(end.free_ends(), [End::B]);
    assert_eq!(end.cable, Some(CableId::new(10).unwrap()));
    assert!(end.message.contains("-Cable 10 α"));
    for id in [2, 3] {
        let rows: Vec<_> = report
            .drafts
            .iter()
            .filter(|d| d.target == ObjectRef::Conductor(c(id)))
            .collect();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].kind, DraftDiagnosticKind::UnterminatedConductor);
        assert_eq!(rows[0].free_ends(), [End::A, End::B]);
    }
    assert_eq!(
        report
            .drafts
            .iter()
            .map(|d| d.free_ends().len())
            .sum::<usize>(),
        5
    );
    let empty = report
        .drafts
        .iter()
        .find(|d| d.kind == DraftDiagnosticKind::EmptyCable)
        .unwrap();
    assert_eq!(empty.target, ObjectRef::Cable(CableId::new(20).unwrap()));
    assert!(empty.message.contains("-Cable 20 α"));
    assert!(empty.free_ends().is_empty());
    assert_eq!(ProjectDiagnostics::from_session(&session), report);
    assert_eq!(session.project(), &before);
    assert_eq!(session.revision(), revision);
    assert_eq!(session.is_dirty(), dirty);
    assert_eq!(session.undo_len(), 0);
}
#[test]
fn bundled_source_bodies_do_not_add_physical_drafts_and_invalid_references_still_fail() {
    let mut p = fixture();
    let before = ProjectDiagnostics::from_session(&Session::new(p.clone())).drafts;
    let body = decode_project(include_str!("fixtures/sensor-module-v3.json")).unwrap();
    let source = DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(1).unwrap(),
    );
    p.insert_definition(Arc::new(
        SubsystemRevision::new(source, SubsystemId::new(10).unwrap(), body).unwrap(),
    ))
    .unwrap();
    assert_eq!(
        ProjectDiagnostics::from_session(&Session::new(p.clone())).drafts,
        before
    );
    let mut data: serde_json::Value = serde_json::from_str(&encode_project(&p).unwrap()).unwrap();
    data["conductors"][0]["a"] = serde_json::json!("0000000000000000000000000000ffff");
    assert!(decode_project(&data.to_string()).is_err());
}
#[test]
fn adding_a_spare_replaces_an_empty_cable_draft_and_undo_restores_exact_observation() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    doc.save().unwrap();
    let before = doc.session().project().clone();
    let observed = ProjectDiagnostics::from_session(doc.session());
    let cable = doc
        .session()
        .project()
        .cable(CableId::new(20).unwrap())
        .unwrap();
    let id = c(900);
    let target = Cable::new(
        cable.id(),
        cable.designation(),
        cable.endpoint(End::A),
        cable.endpoint(End::B),
        [id],
    )
    .unwrap();
    let proposal = preview_cable_assignment_with_spares(
        doc.session(),
        target,
        Default::default(),
        [id].into(),
    )
    .unwrap();
    ActionDispatcher::default()
        .invoke(
            &ActionRegistry::builtins(),
            ActionInvocation {
                input_id: InputId::new(1).unwrap(),
                action: ActionId::new("project.cables.edit").unwrap(),
                source: InvocationSource::Menu,
                repeat: false,
                context: ActionContext::for_session(doc.session()),
                parameters: ActionParameters::Cable(Box::new(proposal)),
            },
            Some(&mut doc),
        )
        .unwrap();
    let current = ProjectDiagnostics::from_session(doc.session());
    assert_ne!(current.revision, observed.revision);
    assert!(
        !current
            .drafts
            .iter()
            .any(|d| d.kind == DraftDiagnosticKind::EmptyCable)
    );
    assert_eq!(
        current
            .drafts
            .iter()
            .filter(|d| d.kind == DraftDiagnosticKind::UnterminatedConductor)
            .count(),
        3
    );
    assert_eq!(
        current
            .drafts
            .iter()
            .map(|d| d.free_ends().len())
            .sum::<usize>(),
        7
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
    let restored = ProjectDiagnostics::from_session(doc.session());
    assert_eq!(restored.drafts, observed.drafts);
    assert_ne!(restored.revision, observed.revision);
    assert_eq!(doc.session().redo_len(), 1);
}
