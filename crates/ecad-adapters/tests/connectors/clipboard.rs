//! Paste a real assembly across sheets with fresh identities, independent wiring and exact history.
use super::*;

fn invoke(
    d: &mut Document<JsonFile>,
    dispatcher: &mut ActionDispatcher,
    n: u64,
    view: ViewId,
    targets: BTreeSet<ObjectRef>,
    action: &str,
    parameters: ActionParameters,
) -> ActionOutcome {
    let mut context = ActionContext::for_session(d.session());
    context.view = Some(view);
    context.focus = ActionFocus::Canvas;
    context.selection = targets;
    dispatcher
        .invoke(
            &ActionRegistry::builtins(),
            ActionInvocation {
                input_id: InputId::new(n).unwrap(),
                action: ActionId::new(action).unwrap(),
                source: InvocationSource::Toolbar,
                repeat: false,
                context,
                parameters,
            },
            Some(d),
        )
        .unwrap()
}

#[test]
fn paste_connector_assembly_across_sheets_renumbers_and_remaps_both_cores() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(fixture(), JsonFile::new(dir.path().join("copy.json")));
    create(&mut d, true);
    let old = d.session().project().clone();
    let revision = d.session().revision();
    let mut actions = ActionDispatcher::default();
    invoke(
        &mut d,
        &mut actions,
        1,
        view(1),
        [ObjectRef::Cable(cable())].into(),
        "drawing.selection.copy",
        ActionParameters::None,
    );
    assert_eq!(revision, d.session().revision());
    let mut n = 1000;
    let mut ids = || {
        n += 1;
        Ok(n)
    };
    let plan = d.session().prepare_sheet_paste(view(2), &mut ids).unwrap();
    invoke(
        &mut d,
        &mut actions,
        2,
        view(2),
        BTreeSet::new(),
        "drawing.selection.paste",
        ActionParameters::SheetPaste(Box::new(plan)),
    );
    let after = d.session().project().clone();
    let c = after.cables().find(|c| c.id() != cable()).unwrap();
    assert_ne!(c.designation(), old.cable(cable()).unwrap().designation());
    let link = after.symbol_cable_link(view(2), c.id()).unwrap();
    assert_ne!(link.a, sid(1));
    assert_eq!(after.devices().len(), 4);
    for wire in c.conductors() {
        let w = after.conductor(wire).unwrap();
        assert!(old.conductor(wire).is_none());
        for end in [End::A, End::B] {
            let terminal = w.endpoint(end).unwrap();
            assert!(old.terminal_owner(terminal).is_none());
            assert_eq!(
                after.terminal_owner(terminal),
                Some(c.connector(end).unwrap().device)
            );
        }
    }
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &old);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
    d.save().unwrap();
    assert_eq!(
        Document::open(JsonFile::new(dir.path().join("copy.json")))
            .unwrap()
            .session()
            .project(),
        &after
    );
}

#[test]
fn copy_one_end_of_a_wire_keeps_the_other_end_free_and_reserves_its_number() {
    let mut p = fixture();
    let source = p.symbol_representation(sid(11)).unwrap();
    let other = p.symbol_representation(sid(12)).unwrap();
    let ends = [source, other].map(|s| s.pins.values().next().unwrap().clone());
    let points = ends
        .each_ref()
        .map(|e| p.drawing().terminal_anchor(e.anchor).unwrap().position)
        .to_vec();
    let wire = ConductorId::new(50).unwrap();
    let route = RouteId::new(50).unwrap();
    p.insert_conductor(Conductor::new(
        wire,
        Some(ends[0].terminal),
        Some(ends[1].terminal),
    ))
    .unwrap();
    p.set_wire_number(wire, Some("W009".into())).unwrap();
    p.insert_drawing_route(DrawingRoute {
        id: route,
        view: view(2),
        conductor: wire,
        anchors: ends.map(|e| Some(e.anchor)),
        points,
        mode: RouteMode::Free,
        appearance: Default::default(),
    })
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(p, JsonFile::new(dir.path().join("wire.json")));
    let mut actions = ActionDispatcher::default();
    invoke(
        &mut d,
        &mut actions,
        1,
        view(2),
        [ObjectRef::Symbol(sid(11)), ObjectRef::Route(route)].into(),
        "drawing.selection.copy",
        ActionParameters::None,
    );
    // Later edits to the source cannot alter the clipboard.
    d.execute(
        d.session().revision(),
        Command::ReplaceWireNumbers([(wire, Some("W010".into()))].into()),
    )
    .unwrap();
    let mut n = 1500;
    let plan = d
        .session()
        .prepare_sheet_paste(view(2), &mut || {
            n += 1;
            Ok(n)
        })
        .unwrap();
    invoke(
        &mut d,
        &mut actions,
        2,
        view(2),
        BTreeSet::new(),
        "drawing.selection.paste",
        ActionParameters::SheetPaste(Box::new(plan)),
    );
    let p = d.session().project();
    let pasted = p.drawing().routes().find(|r| r.id != route).unwrap();
    assert!(pasted.anchors[0].is_some());
    assert!(pasted.anchors[1].is_none());
    assert_eq!(p.wire_number(pasted.conductor), Some("W011"));
    assert_eq!(p.wire_number(wire), Some("W010"));
    assert_ne!(
        p.conductor(pasted.conductor).unwrap().endpoint(End::A),
        p.conductor(wire).unwrap().endpoint(End::A)
    );
    assert!(
        p.conductor(pasted.conductor)
            .unwrap()
            .endpoint(End::B)
            .is_none()
    );
    assert!(p.conductor(wire).unwrap().endpoint(End::B).is_some());
}
