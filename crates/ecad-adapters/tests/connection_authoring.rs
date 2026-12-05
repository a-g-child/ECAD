//! Real drawing deletion and closed connection actions preserve electrical identity and exact history.
#[path = "symbols/support.rs"]
#[allow(dead_code)] // Shared fixture also supplies movement helpers to the symbol suite.
mod support;
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeSet;
fn invoke(
    d: &mut Document<JsonFile>,
    id: &str,
    selection: BTreeSet<ObjectRef>,
    parameters: ActionParameters,
    input: u64,
) -> ActionOutcome {
    let mut context = ActionContext::for_session(d.session());
    context.view = Some(ViewId::new(1).unwrap());
    context.selection = selection;
    ActionDispatcher::default()
        .invoke(
            &ActionRegistry::builtins(),
            ActionInvocation {
                input_id: InputId::new(input).unwrap(),
                action: ActionId::new(id).unwrap(),
                source: InvocationSource::Toolbar,
                repeat: false,
                context,
                parameters,
            },
            Some(d),
        )
        .unwrap()
}
fn point(x: i64, y: i64) -> DrawingPoint {
    DrawingPoint { x, y }
}
#[test]
fn complete_connection_is_one_transaction_and_rejects_ambiguous_or_invalid_proposals() {
    let mut s = Session::new(support::project());
    s.execute_batch(s.revision(), support::place(1, 0)).unwrap();
    s.execute_batch(s.revision(), support::place(2, 80000))
        .unwrap();
    let directory = tempfile::tempdir().unwrap();
    let mut d = Document::new(
        s.project().clone(),
        JsonFile::new(directory.path().join("connection.json")),
    );
    let before = d.session().project().clone();
    let view = ViewId::new(1).unwrap();
    let anchors = [AnchorId::new(12).unwrap(), AnchorId::new(21).unwrap()];
    let geometry = vec![
        point(25000, 5000),
        point(50000, 5000),
        point(50000, 25000),
        point(75000, 25000),
        point(75000, 5000),
    ];
    let preview = preview_connection(
        d.session(),
        view,
        anchors,
        geometry.clone(),
        RouteId::new(10).unwrap(),
        ConductorId::new(10).unwrap(),
        ConnectionChoice::New { parallel: false },
    )
    .unwrap();
    assert_eq!(d.session().project(), &before);
    invoke(
        &mut d,
        "drawing.conductor.create",
        BTreeSet::new(),
        ActionParameters::Connection(Box::new(preview)),
        1,
    );
    let connected = d.session().project().clone();
    assert_eq!(connected.devices().count(), 2);
    assert_eq!(connected.conductors().count(), 1);
    assert_eq!(d.session().undo_len(), 1);
    assert_eq!(
        connected
            .drawing()
            .route(RouteId::new(10).unwrap())
            .unwrap()
            .points,
        geometry
    );
    let repeated = preview_connection(
        d.session(),
        view,
        anchors,
        geometry.clone(),
        RouteId::new(11).unwrap(),
        ConductorId::new(11).unwrap(),
        ConnectionChoice::New { parallel: false },
    );
    assert_eq!(repeated.unwrap_err(), ConnectionError::ExistingConnections);
    assert!(
        preview_connection(
            d.session(),
            view,
            [anchors[0], anchors[0]],
            geometry.clone(),
            RouteId::new(11).unwrap(),
            ConductorId::new(11).unwrap(),
            ConnectionChoice::New { parallel: true }
        )
        .is_err()
    );
    assert!(
        preview_connection(
            d.session(),
            view,
            anchors,
            vec![point(25000, 5000), point(75000, 6000)],
            RouteId::new(11).unwrap(),
            ConductorId::new(11).unwrap(),
            ConnectionChoice::New { parallel: true }
        )
        .is_err()
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &connected);
    d.save().unwrap();
    assert_eq!(
        decode_project(&std::fs::read_to_string(directory.path().join("connection.json")).unwrap())
            .unwrap(),
        connected
    );
}
#[test]
fn existing_connections_keep_ab_identity_select_existing_routes_and_never_infer_adoption() {
    let s = support::wired();
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(
        s.project().clone(),
        JsonFile::new(dir.path().join("existing.json")),
    );
    let view = ViewId::new(1).unwrap();
    let anchors = [AnchorId::new(21).unwrap(), AnchorId::new(12).unwrap()];
    let geometry = vec![point(75000, 5000), point(25000, 5000)];
    let before = d.session().project().clone();
    let revision = d.session().revision();
    let preview = preview_connection(
        d.session(),
        view,
        anchors,
        geometry.clone(),
        RouteId::new(50).unwrap(),
        ConductorId::new(50).unwrap(),
        ConnectionChoice::Existing(ConductorId::new(1).unwrap()),
    )
    .unwrap();
    assert_eq!(preview.route(), RouteId::new(1).unwrap());
    invoke(
        &mut d,
        "drawing.conductor.create",
        BTreeSet::new(),
        ActionParameters::Connection(Box::new(preview)),
        1,
    );
    assert_eq!(d.session().revision(), revision);
    assert_eq!(d.session().project(), &before);
    invoke(
        &mut d,
        "drawing.selection.remove_from_drawing",
        [ObjectRef::Route(RouteId::new(1).unwrap())].into(),
        ActionParameters::None,
        2,
    );
    assert_eq!(d.session().project().conductors().count(), 1);
    let preview = preview_connection(
        d.session(),
        view,
        anchors,
        geometry,
        RouteId::new(50).unwrap(),
        ConductorId::new(50).unwrap(),
        ConnectionChoice::Existing(ConductorId::new(1).unwrap()),
    )
    .unwrap();
    invoke(
        &mut d,
        "drawing.conductor.create",
        BTreeSet::new(),
        ActionParameters::Connection(Box::new(preview)),
        3,
    );
    let route = d
        .session()
        .project()
        .drawing()
        .route(RouteId::new(50).unwrap())
        .unwrap();
    assert_eq!(route.anchors, [Some(anchors[1]), Some(anchors[0])]);
    assert_eq!(route.points, vec![point(25000, 5000), point(75000, 5000)]);
    assert_eq!(d.session().project().conductors().count(), 1);
}
#[test]
fn mixed_graphical_deletion_removes_touching_routes_once_preserves_equipment_and_restores_exactly()
{
    let s = support::wired();
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(
        s.project().clone(),
        JsonFile::new(dir.path().join("deletion.json")),
    );
    let before = d.session().project().clone();
    let view = ViewId::new(1).unwrap();
    assert!(
        drawing_delete_plan(
            &before,
            view,
            &[ObjectRef::Anchor(AnchorId::new(12).unwrap())].into()
        )
        .is_err()
    );
    assert!(
        drawing_delete_plan(
            &before,
            view,
            &[
                ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap()),
                ObjectRef::Device(DeviceId::new(1).unwrap())
            ]
            .into()
        )
        .is_err()
    );
    assert!(
        drawing_delete_plan(
            &before,
            ViewId::new(999).unwrap(),
            &[ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap())].into()
        )
        .is_err()
    );
    invoke(
        &mut d,
        "drawing.selection.remove_from_drawing",
        [
            ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap()),
            ObjectRef::Anchor(AnchorId::new(12).unwrap()),
            ObjectRef::Route(RouteId::new(1).unwrap()),
        ]
        .into(),
        ActionParameters::None,
        1,
    );
    let removed = d.session().project().clone();
    assert_eq!(removed.devices().count(), 2);
    assert_eq!(removed.conductors().count(), 1);
    assert_eq!(removed.symbol_representations().len(), 1);
    assert_eq!(removed.drawing().routes().len(), 0);
    assert_eq!(removed.drawing().terminal_anchors().len(), 2);
    assert_eq!(d.session().undo_len(), 1);
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &removed);
    removed.validate().unwrap();
    d.save().unwrap();
    assert_eq!(
        decode_project(&std::fs::read_to_string(dir.path().join("deletion.json")).unwrap())
            .unwrap(),
        removed
    );
}
