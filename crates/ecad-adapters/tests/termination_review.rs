//! All-view electrical endpoint proposals, exact transaction history and ownership rejection.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeMap;
fn t(n: u128) -> TerminalId {
    TerminalId::new(n).unwrap()
}
fn a(n: u128) -> AnchorId {
    AnchorId::new(n).unwrap()
}
fn r(n: u128) -> RouteId {
    RouteId::new(n).unwrap()
}
fn c() -> ConductorId {
    ConductorId::new(1).unwrap()
}
fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for n in 1..=3 {
        p.insert_device(
            Device::new(
                DeviceId::new(n).unwrap(),
                format!("-X{n}"),
                [Terminal::new(t(n), "1").unwrap()],
            )
            .unwrap(),
        )
        .unwrap();
    }
    p.insert_conductor(Conductor::new(c(), Some(t(1)), Some(t(2))))
        .unwrap();
    for v in 1..=2 {
        let view = ViewId::new(v).unwrap();
        p.insert_drawing_view(DrawingView {
            id: view,
            name: format!("View {v}"),
            overrides: Default::default(),
        })
        .unwrap();
        for n in 1..=3 {
            p.insert_terminal_anchor(TerminalAnchor {
                label_offset: Default::default(),
                id: a((v - 1) * 3 + n),
                view,
                terminal: t(n),
                position: DrawingPoint {
                    x: i64::try_from(n * 1000).unwrap(),
                    y: i64::try_from(v * 2000 + n * 100).unwrap(),
                },
            })
            .unwrap();
        }
        p.insert_drawing_route(DrawingRoute {
            id: r(v),
            view,
            conductor: c(),
            anchors: [Some(a((v - 1) * 3 + 1)), Some(a((v - 1) * 3 + 2))],
            points: vec![
                DrawingPoint {
                    x: 1000,
                    y: i64::try_from(v * 2000 + 100).unwrap(),
                },
                DrawingPoint {
                    x: 2000,
                    y: i64::try_from(v * 2000 + 100).unwrap(),
                },
                DrawingPoint {
                    x: 2000,
                    y: i64::try_from(v * 2000 + 200).unwrap(),
                },
            ],
            mode: RouteMode::Orthogonal,
            appearance: Default::default(),
        })
        .unwrap();
    }
    p
}
fn map(
    choice1: TerminationRouteChoice,
    choice2: TerminationRouteChoice,
) -> BTreeMap<RouteId, TerminationRouteChoice> {
    [(r(1), choice1), (r(2), choice2)].into()
}
fn commit(
    doc: &mut Document<JsonFile>,
    preview: TerminationPreview,
) -> Result<ActionOutcome, ActionDispatchError<ProjectFileError>> {
    let mut context = ActionContext::for_session(doc.session());
    context.selection = [ObjectRef::Conductor(c())].into();
    ActionDispatcher::default().invoke(
        &ActionRegistry::builtins(),
        ActionInvocation {
            input_id: InputId::new(1).unwrap(),
            action: ActionId::new("drawing.conductor.termination").unwrap(),
            source: InvocationSource::Menu,
            repeat: false,
            context,
            parameters: ActionParameters::Termination(Box::new(preview)),
        },
        Some(doc),
    )
}
#[test]
fn reconnect_resolves_both_views_and_reopens_with_exact_single_step_undo() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("project.json");
    let mut doc = Document::new(fixture(), JsonFile::new(&path));
    doc.save().unwrap();
    let before = doc.session().project().clone();
    let preview = preview_termination(
        doc.session(),
        c(),
        End::A,
        Some(t(3)),
        map(
            TerminationRouteChoice::Anchor(a(3)),
            TerminationRouteChoice::Anchor(a(6)),
        ),
    )
    .unwrap();
    assert_eq!(doc.session().project(), &before);
    assert_eq!(
        preview.candidate().conductor(c()).unwrap().endpoint(End::A),
        Some(t(3))
    );
    commit(&mut doc, preview).unwrap();
    assert_eq!(doc.session().undo_len(), 1);
    let after = doc.session().project().clone();
    for (id, anchor) in [(r(1), a(3)), (r(2), a(6))] {
        let route = after.drawing().route(id).unwrap();
        let old = before.drawing().route(id).unwrap();
        assert_eq!(route.anchors, [Some(anchor), old.anchors[1]]);
        assert_eq!(route.points.last(), old.points.last());
        assert_eq!(route.appearance, old.appearance);
    }
    assert_eq!(
        after.devices().collect::<Vec<_>>(),
        before.devices().collect::<Vec<_>>()
    );
    doc.save().unwrap();
    assert_eq!(
        Document::open(JsonFile::new(&path))
            .unwrap()
            .session()
            .project(),
        &after
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
    doc.redo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &after);
}
#[test]
fn disconnect_preserves_free_end_geometry_and_explicit_route_removal_undoes_exactly() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let before = doc.session().project().clone();
    let preview = preview_termination(
        doc.session(),
        c(),
        End::B,
        None,
        map(TerminationRouteChoice::Free, TerminationRouteChoice::Remove),
    )
    .unwrap();
    commit(&mut doc, preview).unwrap();
    let after = doc.session().project();
    assert_eq!(after.conductor(c()).unwrap().endpoint(End::B), None);
    assert_eq!(
        after.drawing().route(r(1)).unwrap().points,
        before.drawing().route(r(1)).unwrap().points
    );
    assert_eq!(
        after.drawing().route(r(1)).unwrap().anchors,
        [Some(a(1)), None]
    );
    assert!(after.drawing().route(r(2)).is_none());
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
}
#[test]
fn incomplete_foreign_wrong_view_and_wrong_terminal_maps_never_mutate_the_session() {
    let session = Session::new(fixture());
    let before = session.project().clone();
    let mut partial = BTreeMap::new();
    partial.insert(r(1), TerminationRouteChoice::Anchor(a(3)));
    let mut foreign = map(
        TerminationRouteChoice::Anchor(a(3)),
        TerminationRouteChoice::Anchor(a(6)),
    );
    foreign.insert(r(99), TerminationRouteChoice::Remove);
    for choices in [
        partial,
        foreign,
        map(
            TerminationRouteChoice::Anchor(a(6)),
            TerminationRouteChoice::Anchor(a(3)),
        ),
        map(
            TerminationRouteChoice::Anchor(a(2)),
            TerminationRouteChoice::Anchor(a(6)),
        ),
        map(TerminationRouteChoice::Free, TerminationRouteChoice::Remove),
    ] {
        assert!(preview_termination(&session, c(), End::A, Some(t(3)), choices).is_err());
        assert_eq!(session.project(), &before);
        assert_eq!(session.undo_len(), 0);
    }
}
#[test]
fn no_op_preserves_redo_and_old_session_proposals_cannot_commit() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let preview = preview_termination(
        doc.session(),
        c(),
        End::A,
        Some(t(3)),
        map(
            TerminationRouteChoice::Anchor(a(3)),
            TerminationRouteChoice::Anchor(a(6)),
        ),
    )
    .unwrap();
    let stale = preview.clone();
    commit(&mut doc, preview).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    let revision = doc.session().revision();
    let noop = preview_termination(
        doc.session(),
        c(),
        End::A,
        Some(t(1)),
        map(
            TerminationRouteChoice::Anchor(a(1)),
            TerminationRouteChoice::Anchor(a(4)),
        ),
    )
    .unwrap();
    commit(&mut doc, noop).unwrap();
    assert_eq!(doc.session().revision(), revision);
    assert_eq!(doc.session().redo_len(), 1);
    doc.redo(doc.session().revision()).unwrap();
    let before = doc.session().project().clone();
    assert!(commit(&mut doc, stale).is_err());
    assert_eq!(doc.session().project(), &before);
}
#[test]
fn cable_and_unexposed_hierarchy_rejections_preserve_complete_state() {
    let mut p = fixture();
    p.insert_cable(
        Cable::new(
            CableId::new(1).unwrap(),
            "-C1",
            CableEndpoint::Device(DeviceId::new(1).unwrap()),
            CableEndpoint::Device(DeviceId::new(2).unwrap()),
            [c()],
        )
        .unwrap(),
    )
    .unwrap();
    let session = Session::new(p);
    let before = session.project().clone();
    assert!(
        preview_termination(
            &session,
            c(),
            End::A,
            Some(t(3)),
            map(
                TerminationRouteChoice::Anchor(a(3)),
                TerminationRouteChoice::Anchor(a(6))
            )
        )
        .is_err()
    );
    assert_eq!(session.project(), &before);
    let mut p = fixture();
    p.insert_subsystem(Subsystem::new(SubsystemId::new(1).unwrap(), "Hidden", None).unwrap())
        .unwrap();
    p.set_device_subsystem(
        DeviceId::new(3).unwrap(),
        Some(SubsystemId::new(1).unwrap()),
    )
    .unwrap();
    let session = Session::new(p);
    let before = session.project().clone();
    assert!(
        preview_termination(
            &session,
            c(),
            End::A,
            Some(t(3)),
            map(
                TerminationRouteChoice::Anchor(a(3)),
                TerminationRouteChoice::Anchor(a(6))
            )
        )
        .is_err()
    );
    assert_eq!(session.project(), &before);
}
