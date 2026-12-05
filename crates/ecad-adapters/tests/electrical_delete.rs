//! Project deletion removes real tree identities and restores exact electrical/drawing state on undo.
#[path = "symbols/support.rs"]
#[allow(dead_code)]
mod support;
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::collections::BTreeSet;
fn view() -> ViewId {
    ViewId::new(1).unwrap()
}
fn delete(s: &mut Session, targets: impl IntoIterator<Item = ObjectRef>) {
    let commands =
        electrical_delete_plan(s.project(), view(), &targets.into_iter().collect()).unwrap();
    s.execute_batch(s.revision(), commands).unwrap();
    s.project().validate().unwrap();
}
fn cycle(s: &mut Session, before: &Project) {
    let after = s.project().clone();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), before);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &after);
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        after
    );
}
#[test]
fn device_deletion_removes_all_placements_connected_wires_and_numbers_in_one_exact_undo() {
    let mut s = support::wired();
    let mut second = support::representation(3, 1, DrawingPoint { x: 0, y: 60000 });
    second.mirrored = [true, false];
    second.view = ViewId::new(2).unwrap();
    s.execute_batch(
        s.revision(),
        vec![
            Command::Drawing(DrawingCommand::InsertView(DrawingView {
                id: ViewId::new(2).unwrap(),
                name: "Second drawing".into(),
                overrides: Default::default(),
            })),
            SymbolCommand::InsertRepresentation(Box::new(second)).into(),
            Command::ReplaceWireNumbers(
                [(ConductorId::new(1).unwrap(), Some("W-101".into()))].into(),
            ),
        ],
    )
    .unwrap();
    let before = s.project().clone();
    let history = s.undo_len();
    delete(
        &mut s,
        [
            ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap()),
            ObjectRef::Anchor(AnchorId::new(12).unwrap()),
            ObjectRef::Route(RouteId::new(1).unwrap()),
        ],
    );
    assert_eq!(s.undo_len(), history + 1);
    assert!(s.project().device(DeviceId::new(1).unwrap()).is_none());
    assert!(
        s.project()
            .terminal_owner(TerminalId::new(12).unwrap())
            .is_none()
    );
    assert_eq!(s.project().symbol_representations().count(), 1);
    assert_eq!(s.project().drawing().routes().count(), 0);
    assert_eq!(s.project().conductors().count(), 0);
    assert!(s.project().device(DeviceId::new(2).unwrap()).is_some());
    cycle(&mut s, &before);
}
#[test]
fn deleting_a_whole_wire_removes_its_electrical_identity_but_keeps_both_devices() {
    let mut s = support::wired();
    let before = s.project().clone();
    delete(&mut s, [ObjectRef::Route(RouteId::new(1).unwrap())]);
    assert_eq!(s.project().conductors().count(), 0);
    assert_eq!(s.project().devices().count(), 2);
    assert_eq!(s.project().symbol_representations().count(), 2);
    cycle(&mut s, &before);
}
#[test]
fn device_deletion_removes_cable_and_spares_but_never_the_device_at_its_other_end() {
    let mut s = support::wired();
    let spare = ConductorId::new(2).unwrap();
    let cable = CableId::new(1).unwrap();
    s.execute_batch(
        s.revision(),
        vec![
            Command::InsertConductor(Conductor::new(spare, None, None)),
            Command::InsertCable(
                Cable::new(
                    cable,
                    "-C1",
                    CableEndpoint::Device(DeviceId::new(1).unwrap()),
                    CableEndpoint::Device(DeviceId::new(2).unwrap()),
                    [ConductorId::new(1).unwrap(), spare],
                )
                .unwrap(),
            ),
        ],
    )
    .unwrap();
    let before = s.project().clone();
    delete(&mut s, [ObjectRef::Device(DeviceId::new(1).unwrap())]);
    assert_eq!(s.project().cables().count(), 0);
    assert_eq!(s.project().conductors().count(), 0);
    assert_eq!(s.project().devices().count(), 1);
    cycle(&mut s, &before);
}
#[test]
fn deleting_one_cable_core_retains_other_cores_and_screen_identity_with_exact_undo() {
    let mut s = support::wired();
    let wire = ConductorId::new(1).unwrap();
    let spare = ConductorId::new(2).unwrap();
    let cable = CableId::new(1).unwrap();
    let structure = CableStructure::new(
        [CablePair::new(PairId::new(1).unwrap(), [wire, spare]).unwrap()],
        [CableShield::new(ShieldId::new(1).unwrap(), [wire, spare]).unwrap()],
        [ScreenBond::new(
            ScreenBondId::new(1).unwrap(),
            ShieldId::new(1).unwrap(),
            End::A,
            TerminalId::new(11).unwrap(),
        )],
    )
    .unwrap();
    s.execute_batch(
        s.revision(),
        vec![
            Command::InsertConductor(Conductor::new(spare, None, None)),
            Command::InsertCable(
                Cable::new(
                    cable,
                    "-C1",
                    CableEndpoint::Device(DeviceId::new(1).unwrap()),
                    CableEndpoint::Device(DeviceId::new(2).unwrap()),
                    [wire, spare],
                )
                .unwrap()
                .with_structure(structure)
                .unwrap(),
            ),
        ],
    )
    .unwrap();
    let before = s.project().clone();
    delete(&mut s, [ObjectRef::Conductor(wire)]);
    let c = s.project().cable(cable).unwrap();
    assert_eq!(c.conductors().collect::<Vec<_>>(), vec![spare]);
    assert_eq!(c.structure().pairs().count(), 0);
    assert_eq!(
        c.structure()
            .shields()
            .next()
            .unwrap()
            .cores()
            .collect::<Vec<_>>(),
        vec![spare]
    );
    assert_eq!(c.structure().bonds().count(), 1);
    cycle(&mut s, &before);
}
#[test]
fn drawing_only_removal_keeps_the_equipment_available_for_another_placement() {
    let mut s = support::wired();
    let before = s.project().clone();
    let commands = drawing_delete_plan(
        s.project(),
        view(),
        &[ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap())].into(),
    )
    .unwrap();
    s.execute_batch(s.revision(), commands).unwrap();
    assert_eq!(s.project().devices().count(), 2);
    assert_eq!(s.project().conductors().count(), 1);
    assert_eq!(s.project().symbol_representations().count(), 1);
    cycle(&mut s, &before);
}
#[test]
fn unsupported_and_cross_view_selections_preserve_the_exact_document_and_redo() {
    let mut s = support::wired();
    s.execute(
        s.revision(),
        Command::SetProperty {
            target: ObjectRef::Device(DeviceId::new(1).unwrap()),
            property: PropertyId::Designation,
            value: PropertyValue::Text("-TEMP".into()),
        },
    )
    .unwrap();
    s.undo(s.revision()).unwrap();
    let before = s.project().clone();
    let revision = s.revision();
    for selection in [
        BTreeSet::new(),
        [ObjectRef::Anchor(AnchorId::new(12).unwrap())].into(),
        [ObjectRef::Terminal(TerminalId::new(12).unwrap())].into(),
    ] {
        assert!(electrical_delete_plan(s.project(), view(), &selection).is_err());
    }
    assert!(
        electrical_delete_plan(
            s.project(),
            ViewId::new(999).unwrap(),
            &[ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap())].into()
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.redo_len(), 1);
}

#[path = "properties/support.rs"]
#[allow(dead_code)]
mod ownership;
#[test]
fn pinned_electrical_ownership_rejects_the_whole_delete_without_losing_history() {
    let mut s = support::wired();
    let instance = ownership::pinned(&mut s);
    let device = *instance.ids().devices.values().next().unwrap();
    let before = s.project().clone();
    let revision = s.revision();
    let history = s.undo_len();
    for protected in [
        ObjectRef::Device(device),
        ObjectRef::Subsystem(instance.root()),
    ] {
        assert!(
            electrical_delete_plan(
                s.project(),
                view(),
                &[
                    protected,
                    ObjectRef::Symbol(SymbolRepresentationId::new(1).unwrap())
                ]
                .into()
            )
            .is_err()
        );
    }
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.undo_len(), history);
}
#[test]
fn nested_interfaces_and_existing_demo_cables_leave_no_dangling_tree_objects() {
    let project = ownership::fixture();
    let device = project
        .devices()
        .find(|d| d.designation() == "-Sensor")
        .unwrap()
        .id();
    let terminals: BTreeSet<_> = project
        .device(device)
        .unwrap()
        .terminals()
        .map(|t| t.id())
        .collect();
    let mut s = Session::new(project);
    let before = s.project().clone();
    delete(&mut s, [ObjectRef::Device(device)]);
    assert!(s.project().device(device).is_none());
    assert!(
        !s.project()
            .ports()
            .any(|p| terminals.contains(&p.terminal()))
    );
    assert!(!s.project().conductors().any(|w| {
        [End::A, End::B]
            .into_iter()
            .any(|e| w.endpoint(e).is_some_and(|t| terminals.contains(&t)))
    }));
    cycle(&mut s, &before);
}

#[path = "support/cable_part_fixture.rs"]
mod cable_parts;
#[test]
fn deleted_mapped_cores_clear_only_invalid_selection_and_undo_restores_complete_mapping() {
    let before = cable_parts::selected();
    let mut s = Session::new(before.clone());
    delete(&mut s, [ObjectRef::Conductor(cable_parts::wire(1))]);
    let state = s.project().cable_part_state(cable_parts::cable(1)).unwrap();
    assert!(state.assignment.is_none());
    assert!(!state.requirements.contains_key(&cable_parts::wire(1)));
    let mut retained = cable_parts::state().requirements;
    retained.remove(&cable_parts::wire(1));
    assert_eq!(state.requirements, retained);
    assert!(s.project().cable_part(cable_parts::reference()).is_some());
    cycle(&mut s, &before);
}

#[test]
fn empty_subsystem_left_after_device_deletion_can_be_deleted_and_restored_exactly() {
    let project = ownership::fixture();
    let sensor = project
        .devices()
        .find(|d| d.designation() == "-Sensor")
        .unwrap();
    let device = sensor.id();
    let group = sensor.subsystem().unwrap();
    let parent = project.subsystem(group).unwrap().parent().unwrap();
    let mut s = Session::new(project);
    delete(&mut s, [ObjectRef::Device(device)]);
    let empty = s.project().clone();
    assert!(empty.subsystem(group).is_some());
    delete(&mut s, [ObjectRef::Subsystem(group)]);
    assert!(s.project().subsystem(group).is_none());
    assert!(s.project().subsystem(parent).is_some());
    cycle(&mut s, &empty);
}

#[test]
fn empty_subsystem_scope_layout_is_removed_with_its_container_and_restored_on_undo() {
    let mut s = Session::new(support::project());
    let group = SubsystemId::new(300).unwrap();
    let sheet = SheetId::new(1).unwrap();
    s.execute_batch(
        s.revision(),
        vec![
            Command::InsertSubsystem(Subsystem::new(group, "Empty assembly", None).unwrap()),
            Command::HierarchyDrawings(
                [(
                    sheet,
                    Some(HierarchyDrawing {
                        scope: Some(group),
                        ..Default::default()
                    }),
                )]
                .into(),
            ),
        ],
    )
    .unwrap();
    let before = s.project().clone();
    delete(&mut s, [ObjectRef::Subsystem(group)]);
    assert!(s.project().subsystem(group).is_none());
    assert!(!s.project().hierarchy_drawings().contains_key(&sheet));
    cycle(&mut s, &before);
}

#[test]
fn nonempty_subsystem_rejects_without_mutation_and_selected_empty_children_delete_before_parent() {
    let mut s = Session::new(support::project());
    let parent = SubsystemId::new(300).unwrap();
    let child = SubsystemId::new(200).unwrap();
    s.execute_batch(
        s.revision(),
        vec![
            Command::InsertSubsystem(Subsystem::new(parent, "Parent", None).unwrap()),
            Command::InsertSubsystem(Subsystem::new(child, "Child", Some(parent)).unwrap()),
        ],
    )
    .unwrap();
    let before = s.project().clone();
    let revision = s.revision();
    assert_eq!(
        electrical_delete_plan(s.project(), view(), &[ObjectRef::Subsystem(parent)].into())
            .unwrap_err(),
        DrawingDeleteError::SubsystemInUse
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), revision);
    delete(
        &mut s,
        [ObjectRef::Subsystem(parent), ObjectRef::Subsystem(child)],
    );
    assert_eq!(s.project().subsystems().count(), 0);
    cycle(&mut s, &before);
}
