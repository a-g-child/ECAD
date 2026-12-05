//! Headless ownership queries and the final registered source-scoped choice.
use ecad_app::*;
use ecad_domain::*;
fn project() -> Project {
    ecad_adapters::decode_project(include_str!(
        "../../ecad-adapters/tests/fixtures/routed-conveyor-v8.json"
    ))
    .unwrap()
}
fn attach(project: &mut Project, view: ViewId, id: u128) {
    project
        .insert_sheet(
            DrawingSheet {
                id: SheetId::new(id).unwrap(),
                number: format!("S{id}"),
                title: "Same title".into(),
                kind: SheetKind::Schematic,
                paper: SheetPaper::default(),
                template: None,
                entries: Default::default(),
                folder: String::new(),
                inherited_variant: None,
                placement: Some(SheetViewPlacement {
                    view,
                    paper_origin: DrawingPoint::default(),
                    view_origin: DrawingPoint::default(),
                    numerator: 1,
                    denominator: 1,
                }),
            },
            project.sheets().len(),
        )
        .unwrap();
}
#[test]
fn destinations_use_real_ownership_across_views_and_keep_repeated_sheet_placements_distinct() {
    let mut p = project();
    let source = ObjectRef::Device(DeviceId::new(1).unwrap());
    assert!(drawing_destinations(&p, source).is_empty());
    let view = ViewId::new(1).unwrap();
    attach(&mut p, view, 1);
    attach(&mut p, view, 2);
    let second = ViewId::new(2).unwrap();
    p.insert_drawing_view(DrawingView {
        id: second,
        name: "Another appearance".into(),
        overrides: Default::default(),
    })
    .unwrap();
    let mut anchor = p
        .drawing()
        .terminal_anchor(AnchorId::new(1).unwrap())
        .unwrap()
        .clone();
    anchor.id = AnchorId::new(4).unwrap();
    anchor.view = second;
    p.insert_terminal_anchor(anchor).unwrap();
    // A representation in an unattached view is not an actionable destination.
    assert_eq!(drawing_destinations(&p, source).len(), 2);
    attach(&mut p, second, 3);
    let destinations = drawing_destinations(&p, source);
    assert_eq!(destinations.len(), 3);
    assert_eq!(
        destinations.iter().map(|d| d.sheet).collect::<Vec<_>>(),
        vec![
            SheetId::new(1).unwrap(),
            SheetId::new(2).unwrap(),
            SheetId::new(3).unwrap()
        ]
    );
    assert_eq!(destinations[0].target, destinations[1].target);
    assert_ne!(destinations[1].target, destinations[2].target);
    assert_eq!(
        drawing_destinations(&p, ObjectRef::Terminal(TerminalId::new(101).unwrap())),
        destinations
    );
    let mut endpoint = p
        .drawing()
        .terminal_anchor(AnchorId::new(2).unwrap())
        .unwrap()
        .clone();
    endpoint.id = AnchorId::new(5).unwrap();
    endpoint.view = second;
    p.insert_terminal_anchor(endpoint).unwrap();
    let mut route = p.drawing().route(RouteId::new(1).unwrap()).unwrap().clone();
    route.id = RouteId::new(3).unwrap();
    route.view = second;
    route.anchors = [
        Some(AnchorId::new(4).unwrap()),
        Some(AnchorId::new(5).unwrap()),
    ];
    p.insert_drawing_route(route).unwrap();
    let cable = drawing_destinations(&p, ObjectRef::Cable(CableId::new(1).unwrap()));
    assert_eq!(cable.len(), 3);
    assert_eq!(
        cable,
        drawing_destinations(&p, ObjectRef::Conductor(ConductorId::new(1).unwrap()))
    );
    assert!(
        cable
            .iter()
            .all(|row| row.target != ObjectRef::Route(RouteId::new(2).unwrap()))
    );
    let physical = DeviceId::new(99).unwrap();
    p.insert_device(Device::new(physical, "-Unplaced", []).unwrap())
        .unwrap();
    assert!(drawing_destinations(&p, ObjectRef::Device(physical)).is_empty());
    assert!(
        drawing_destinations(&p, ObjectRef::Subsystem(SubsystemId::new(10).unwrap())).is_empty()
    );
}
#[test]
fn registered_choice_validates_relationship_view_sheet_and_input_without_editing() {
    let mut p = project();
    attach(&mut p, ViewId::new(1).unwrap(), 1);
    let source = ObjectRef::Device(DeviceId::new(1).unwrap());
    let good = drawing_destinations(&p, source)[0];
    let dir = tempfile::tempdir().unwrap();
    let mut document = Document::new(p, ecad_adapters::JsonFile::new(dir.path().join("p.json")));
    let mut context = ActionContext::for_session(document.session());
    context.selection.insert(source);
    let mut dispatcher = ActionDispatcher::default();
    let registry = ActionRegistry::builtins();
    let before = document.session().revision();
    let invocation = |input, destination| ActionInvocation {
        input_id: InputId::new(input).unwrap(),
        action: ActionId::new("selection.locate_on_drawing").unwrap(),
        source: InvocationSource::ContextMenu,
        repeat: false,
        context: context.clone(),
        parameters: ActionParameters::DrawingDestination(destination),
    };
    for (index, bad) in [
        DrawingDestination {
            target: ObjectRef::Anchor(AnchorId::new(2).unwrap()),
            ..good
        },
        DrawingDestination {
            view: ViewId::new(2).unwrap(),
            ..good
        },
        DrawingDestination {
            sheet: SheetId::new(2).unwrap(),
            ..good
        },
    ]
    .into_iter()
    .enumerate()
    {
        assert!(matches!(
            dispatcher.invoke(
                &registry,
                invocation(index as u64 + 1, bad),
                Some(&mut document)
            ),
            Err(ActionDispatchError::WrongParameters)
        ));
    }
    let outcome = dispatcher
        .invoke(&registry, invocation(4, good), Some(&mut document))
        .unwrap();
    let ActionOutcome::Request(request) = outcome else {
        panic!("expected navigation")
    };
    assert_eq!(request.context.selection, context.selection);
    assert_eq!(
        request.kind,
        ActionRequestKind::LocateOnDrawing {
            target: good.target,
            sheet: good.sheet
        }
    );
    assert!(matches!(
        dispatcher.invoke(&registry, invocation(4, good), Some(&mut document)),
        Err(ActionDispatchError::ReplayedInput(_))
    ));
    assert_eq!(document.session().revision(), before);
    assert_eq!(document.session().undo_len(), 0);
}
