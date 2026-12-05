//! Cable grouping preserves real wiring and every route, with explicit transfers and exact history.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeSet;
fn core(n: u128) -> ConductorId {
    ConductorId::new(n).unwrap()
}
fn cable(n: u128, members: impl IntoIterator<Item = ConductorId>) -> Cable {
    Cable::new(
        CableId::new(n).unwrap(),
        format!("-C{n}"),
        CableEndpoint::Device(DeviceId::new(1).unwrap()),
        CableEndpoint::Device(DeviceId::new(2).unwrap()),
        members,
    )
    .unwrap()
}
fn fixture() -> Project {
    let mut p = Project::new(ProjectId::new(1).unwrap());
    for n in 1..=2 {
        p.insert_device(
            Device::new(
                DeviceId::new(n).unwrap(),
                format!("-X{n}"),
                (1..=3).map(|t| {
                    Terminal::new(TerminalId::new(n * 10 + t).unwrap(), t.to_string()).unwrap()
                }),
            )
            .unwrap(),
        )
        .unwrap();
    }
    for n in 1..=3 {
        p.insert_conductor(Conductor::new(
            core(n),
            Some(TerminalId::new(10 + n).unwrap()),
            if n == 3 {
                None
            } else {
                Some(TerminalId::new(20 + n).unwrap())
            },
        ))
        .unwrap();
    }
    for v in 1..=2 {
        let view = ViewId::new(v).unwrap();
        p.insert_drawing_view(DrawingView {
            id: view,
            name: format!("View {v}"),
            overrides: Default::default(),
        })
        .unwrap();
        let anchors = [
            AnchorId::new(v * 10 + 1).unwrap(),
            AnchorId::new(v * 10 + 2).unwrap(),
        ];
        for (index, terminal) in [11, 21].into_iter().enumerate() {
            p.insert_terminal_anchor(TerminalAnchor {
                label_offset: Default::default(),
                id: anchors[index],
                view,
                terminal: TerminalId::new(terminal).unwrap(),
                position: DrawingPoint {
                    x: index as i64 * 10000,
                    y: v as i64 * 2000,
                },
            })
            .unwrap();
        }
        p.insert_drawing_route(DrawingRoute {
            id: RouteId::new(v).unwrap(),
            view,
            conductor: core(1),
            anchors: anchors.map(Some),
            points: vec![
                DrawingPoint {
                    x: 0,
                    y: v as i64 * 2000,
                },
                DrawingPoint {
                    x: 10000,
                    y: v as i64 * 2000,
                },
            ],
            mode: RouteMode::Orthogonal,
            appearance: Default::default(),
        })
        .unwrap();
    }
    p
}
fn commit(
    doc: &mut Document<JsonFile>,
    preview: CablePreview,
) -> Result<ActionOutcome, ActionDispatchError<ProjectFileError>> {
    ActionDispatcher::default().invoke(
        &ActionRegistry::builtins(),
        ActionInvocation {
            input_id: InputId::new(1).unwrap(),
            action: ActionId::new("project.cables.edit").unwrap(),
            source: InvocationSource::Menu,
            repeat: false,
            context: ActionContext::for_session(doc.session()),
            parameters: ActionParameters::Cable(Box::new(preview)),
        },
        Some(doc),
    )
}
#[test]
fn creation_and_explicit_transfer_preserve_physical_state_and_empty_sources_offline() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.json");
    let mut p = fixture();
    p.insert_cable(cable(10, [core(1)])).unwrap();
    p.insert_cable(cable(20, [core(2), core(3)])).unwrap();
    p.insert_cable(cable(30, [])).unwrap();
    let mut doc = Document::new(p, JsonFile::new(&path));
    doc.save().unwrap();
    let before = doc.session().project().clone();
    let preview = preview_cable_assignment(
        doc.session(),
        cable(20, [core(1), core(2), core(3)]),
        [core(1)].into(),
    )
    .unwrap();
    assert_eq!(doc.session().project(), &before);
    assert_eq!(preview.changed().len(), 2);
    commit(&mut doc, preview).unwrap();
    assert_eq!(doc.session().undo_len(), 1);
    let after = doc.session().project().clone();
    assert_eq!(after.drawing(), before.drawing());
    assert_eq!(
        after.conductors().collect::<Vec<_>>(),
        before.conductors().collect::<Vec<_>>()
    );
    assert_eq!(
        after
            .cable(CableId::new(10).unwrap())
            .unwrap()
            .conductors()
            .len(),
        0
    );
    assert_eq!(
        after.cable(CableId::new(30).unwrap()),
        before.cable(CableId::new(30).unwrap())
    );
    let report = ConnectionReport::from_session(doc.session());
    assert_eq!(report.conductors().len(), 3);
    assert_eq!(report.cables().len(), 3);
    assert_eq!(
        report.conductor(core(1)).unwrap().cable,
        Some(CableId::new(20).unwrap())
    );
    assert_eq!(
        report.conductor(core(3)).unwrap().state(),
        ConnectionState::BFree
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
fn release_and_remove_grouping_do_not_remove_conductors_routes_or_free_ends() {
    let dir = tempfile::tempdir().unwrap();
    let mut p = fixture();
    p.insert_cable(cable(10, [core(1), core(3)])).unwrap();
    let mut doc = Document::new(p, JsonFile::new(dir.path().join("p.json")));
    let before = doc.session().project().clone();
    let preview =
        preview_cable_assignment(doc.session(), cable(10, [core(3)]), BTreeSet::new()).unwrap();
    commit(&mut doc, preview).unwrap();
    assert_eq!(doc.session().project().conductor_cable(core(1)), None);
    assert_eq!(doc.session().project().drawing(), before.drawing());
    let released = doc.session().project().clone();
    let preview = preview_cable_removal(doc.session(), CableId::new(10).unwrap()).unwrap();
    commit(&mut doc, preview).unwrap();
    assert_eq!(
        doc.session().project().conductors().collect::<Vec<_>>(),
        before.conductors().collect::<Vec<_>>()
    );
    assert_eq!(doc.session().project().drawing(), before.drawing());
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &released);
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
}
#[test]
fn transfers_require_exact_approval_and_incompatible_endpoints_never_change_state() {
    let mut p = fixture();
    p.insert_cable(cable(10, [core(1)])).unwrap();
    let session = Session::new(p);
    let before = session.project().clone();
    let desired = cable(20, [core(1)]);
    for approvals in [BTreeSet::new(), [core(1), core(2)].into()] {
        assert_eq!(
            preview_cable_assignment(&session, desired.clone(), approvals),
            Err(CableReviewError::Transfers)
        );
        assert_eq!(session.project(), &before);
    }
    let reversed = Cable::new(
        CableId::new(20).unwrap(),
        "Wrong",
        CableEndpoint::Device(DeviceId::new(2).unwrap()),
        CableEndpoint::Device(DeviceId::new(1).unwrap()),
        [core(1)],
    )
    .unwrap();
    assert!(preview_cable_assignment(&session, reversed, [core(1)].into()).is_err());
    assert_eq!(session.project(), &before);
    assert_eq!(session.undo_len(), 0);
}
#[test]
fn no_op_preserves_redo_and_stale_proposals_cannot_reassign_membership() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let preview =
        preview_cable_assignment(doc.session(), cable(10, [core(1)]), BTreeSet::new()).unwrap();
    let stale = preview.clone();
    commit(&mut doc, preview).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    let empty = preview_cable_assignment(doc.session(), cable(20, []), BTreeSet::new()).unwrap();
    commit(&mut doc, empty).unwrap();
    doc.undo(doc.session().revision()).unwrap();
    doc.redo(doc.session().revision()).unwrap();
    let current = doc.session().revision();
    let no_op = preview_cable_assignment(doc.session(), cable(20, []), BTreeSet::new()).unwrap();
    assert!(no_op.changed().is_empty());
    commit(&mut doc, no_op).unwrap();
    assert_eq!(doc.session().revision(), current);
    let before = doc.session().project().clone();
    assert!(commit(&mut doc, stale).is_err());
    assert_eq!(doc.session().project(), &before);
}
#[test]
fn identical_edit_after_undo_preserves_pending_redo_and_exact_designation() {
    let dir = tempfile::tempdir().unwrap();
    let mut p = fixture();
    let original = cable(10, []);
    p.insert_cable(original.clone()).unwrap();
    let mut doc = Document::new(p, JsonFile::new(dir.path().join("p.json")));
    let changed = Cable::new(
        original.id(),
        "Company\nCable α",
        original.endpoint(End::A),
        original.endpoint(End::B),
        [core(3)],
    )
    .unwrap();
    let preview = preview_cable_assignment(doc.session(), changed, BTreeSet::new()).unwrap();
    commit(&mut doc, preview).unwrap();
    let after = doc.session().project().clone();
    doc.undo(doc.session().revision()).unwrap();
    let revision = doc.session().revision();
    let noop = preview_cable_assignment(doc.session(), original, BTreeSet::new()).unwrap();
    commit(&mut doc, noop).unwrap();
    assert_eq!(doc.session().revision(), revision);
    assert_eq!(doc.session().redo_len(), 1);
    doc.redo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &after);
}

#[test]
fn new_spares_are_real_free_conductors_with_exact_creation_undo_and_offline_reports() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("spares.json");
    let mut doc = Document::new(fixture(), JsonFile::new(&path));
    let before = doc.session().project().clone();
    let spares: BTreeSet<_> = [core(9001), core(9002)].into();
    let target = cable(10, [core(1), core(9001), core(9002)]);
    let proposal = preview_cable_assignment_with_spares(
        doc.session(),
        target,
        BTreeSet::new(),
        spares.clone(),
    )
    .unwrap();
    assert_eq!(proposal.spares(), &spares);
    assert_eq!(doc.session().project(), &before);
    commit(&mut doc, proposal).unwrap();
    assert_eq!(doc.session().undo_len(), 1);
    let after = doc.session().project().clone();
    assert_eq!(after.drawing(), before.drawing());
    assert_eq!(after.conductors().len(), before.conductors().len() + 2);
    let report = ConnectionReport::from_session(doc.session());
    for id in &spares {
        assert_eq!(
            report.conductor(*id).unwrap().state(),
            ConnectionState::BothFree
        );
        assert_eq!(
            report.conductor(*id).unwrap().cable,
            Some(CableId::new(10).unwrap())
        );
        assert_eq!(after.drawing().conductor_routes(*id).count(), 0);
    }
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
fn new_spares_and_approved_transfers_share_one_transaction_without_rewiring() {
    let dir = tempfile::tempdir().unwrap();
    let mut p = fixture();
    p.insert_cable(cable(10, [core(1)])).unwrap();
    p.insert_cable(cable(20, [core(2)])).unwrap();
    let mut doc = Document::new(p, JsonFile::new(dir.path().join("p.json")));
    let before = doc.session().project().clone();
    let preview = preview_cable_assignment_with_spares(
        doc.session(),
        cable(20, [core(1), core(2), core(9001)]),
        [core(1)].into(),
        [core(9001)].into(),
    )
    .unwrap();
    commit(&mut doc, preview).unwrap();
    let p = doc.session().project();
    assert_eq!(p.drawing(), before.drawing());
    for c in before.conductors() {
        assert_eq!(p.conductor(c.id()), Some(c));
    }
    assert_eq!(
        p.cable(CableId::new(10).unwrap())
            .unwrap()
            .conductors()
            .len(),
        0
    );
    assert_eq!(
        p.conductor_cable(core(9001)),
        Some(CableId::new(20).unwrap())
    );
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
}
#[test]
fn reused_unlisted_over_budget_and_invalid_spare_proposals_never_change_the_session() {
    let session = Session::new(fixture());
    let before = session.project().clone();
    assert!(
        preview_cable_assignment_with_spares(
            &session,
            cable(10, [core(1)]),
            BTreeSet::new(),
            [core(1)].into()
        )
        .is_err()
    );
    assert_eq!(
        preview_cable_assignment_with_spares(
            &session,
            cable(10, []),
            BTreeSet::new(),
            [core(9001)].into()
        ),
        Err(CableReviewError::Spares)
    );
    let excess: BTreeSet<_> = (10000..10000 + MAX_NEW_CABLE_SPARES as u128 + 1)
        .map(core)
        .collect();
    assert_eq!(
        preview_cable_assignment_with_spares(
            &session,
            cable(10, excess.iter().copied()),
            BTreeSet::new(),
            excess
        ),
        Err(CableReviewError::Spares)
    );
    let invalid = Cable::new(
        CableId::new(10).unwrap(),
        "-Invalid",
        CableEndpoint::Device(DeviceId::new(999).unwrap()),
        CableEndpoint::Device(DeviceId::new(2).unwrap()),
        [core(9001)],
    )
    .unwrap();
    assert!(
        preview_cable_assignment_with_spares(
            &session,
            invalid,
            BTreeSet::new(),
            [core(9001)].into()
        )
        .is_err()
    );
    assert_eq!(session.project(), &before);
    assert_eq!(session.undo_len(), 0);
}

#[test]
fn marked_core_transfers_reject_collisions_and_preserve_physical_values_through_undo() {
    let mut p = fixture();
    let description = |mark: &str| ConductorPhysical {
        core_mark: Some(CoreMark::new(mark.into()).unwrap()),
        colours: Some(PhysicalColours::new(vec!["black".into()]).unwrap()),
        nominal_area: Some(NominalArea::parse_mm2("0.75").unwrap()),
    };
    p.set_conductor_physical(core(1), description("1")).unwrap();
    p.set_conductor_physical(core(2), description("1")).unwrap();
    p.insert_cable(cable(10, [core(1)])).unwrap();
    p.insert_cable(cable(20, [core(2)])).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut doc = Document::new(p, JsonFile::new(dir.path().join("marked.json")));
    let before = doc.session().project().clone();
    assert!(matches!(
        preview_cable_assignment(
            doc.session(),
            cable(20, [core(1), core(2)]),
            [core(1)].into()
        ),
        Err(CableReviewError::Model(ModelError::ConductorPhysical(
            ConductorPhysicalError::DuplicateCoreMark { .. }
        )))
    ));
    assert_eq!(doc.session().project(), &before);
    assert_eq!(doc.session().undo_len(), 0);
    // Deliberate mark change plus membership transfer is one validated command batch.
    doc.execute_batch(
        doc.session().revision(),
        vec![
            Command::SetProperty {
                target: ObjectRef::Conductor(core(1)),
                property: PropertyId::CoreMark,
                value: PropertyValue::OptionalText(Some("2".into())),
            },
            Command::RemoveCable(CableId::new(10).unwrap()),
            Command::RemoveCable(CableId::new(20).unwrap()),
            Command::InsertCable(cable(10, [])),
            Command::InsertCable(cable(20, [core(1), core(2)])),
        ],
    )
    .unwrap();
    assert_eq!(doc.session().undo_len(), 1);
    let transferred = doc.session().project().clone();
    assert_eq!(
        transferred.conductor(core(1)).unwrap().physical(),
        &description("2")
    );
    assert_eq!(transferred.drawing(), before.drawing());
    let revision = doc.session().revision();
    assert!(
        doc.execute(
            revision,
            Command::SetProperty {
                target: ObjectRef::Conductor(core(1)),
                property: PropertyId::CoreMark,
                value: PropertyValue::OptionalText(Some("1".into()))
            }
        )
        .is_err()
    );
    assert_eq!(doc.session().revision(), revision);
    assert_eq!(doc.session().project(), &transferred);
    doc.undo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &before);
    doc.redo(doc.session().revision()).unwrap();
    assert_eq!(doc.session().project(), &transferred);
    let preview = preview_cable_removal(doc.session(), CableId::new(20).unwrap()).unwrap();
    commit(&mut doc, preview).unwrap();
    assert_eq!(
        doc.session()
            .project()
            .conductor(core(1))
            .unwrap()
            .physical(),
        &description("2")
    );
}
