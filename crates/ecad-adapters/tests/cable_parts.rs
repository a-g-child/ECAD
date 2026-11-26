//! Cable selection invariants, exact physical/construction intent, history and strict v30 storage.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};
#[path = "support/cable_part_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn closed_selection_preserves_wiring_structure_spares_and_exact_history() {
    let original = project();
    let before = ConnectionReport::from_session(&Session::new(original.clone()));
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(original.clone(), JsonFile::new(dir.path().join("p.json")));
    let preview = preview_cable_part(d.session(), Some(part()), cable(1), state()).unwrap();
    assert_eq!(d.session().project(), &original);
    assert_eq!(preview.candidate(), &selected());
    preview.clone().commit(&mut d).unwrap();
    let after = ConnectionReport::from_session(d.session());
    assert_eq!(
        before.conductors().collect::<Vec<_>>(),
        after.conductors().collect::<Vec<_>>()
    );
    assert_eq!(
        before.cables().collect::<Vec<_>>(),
        after.cables().collect::<Vec<_>>()
    );
    assert_eq!(
        d.session().project().cable(cable(1)).unwrap().structure(),
        &structure()
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &original);
    assert!(preview.commit(&mut d).is_err());
    d.redo(d.session().revision()).unwrap();
    d.save().unwrap();
    assert_eq!(
        Document::open(JsonFile::new(dir.path().join("p.json")))
            .unwrap()
            .session()
            .project(),
        &selected()
    );
}
#[test]
fn total_bijection_includes_actual_spares_and_rejects_foreign_duplicate_and_missing_cores() {
    let mut p = selected();
    let before = p.clone();
    for edit in 0..5 {
        let mut s = state();
        let a = s.assignment.as_mut().unwrap();
        match edit {
            0 => {
                a.cores.remove(&core(103));
            }
            1 => {
                a.cores.insert(core(101), wire(1));
            }
            2 => {
                a.cores.insert(core(101), wire(4));
            }
            3 => {
                a.cores.remove(&core(103));
                a.cores.insert(core(999), wire(3));
            }
            _ => {
                s.requirements.insert(wire(4), CoreRequirement::default());
            }
        }
        assert!(p.set_cable_part_state(cable(1), s).is_err());
        assert_eq!(p, before);
    }
    let empty = state();
    assert!(p.set_cable_part_state(cable(2), empty).is_err());
    assert_eq!(p, before);
    assert!(p.remove_cable(cable(1)).is_err());
    assert!(p.remove_cable_part(reference()).is_err());
    assert_eq!(p, before);
}
#[test]
fn incompatible_roles_ratings_and_exact_area_cannot_be_acknowledged_away() {
    let mut p = selected();
    let before = p.clone();
    for edit in 0..3 {
        let mut s = state();
        s.assignment.as_mut().unwrap().allow_unverified = true;
        let r = s.requirements.get_mut(&wire(1)).unwrap();
        match edit {
            0 => r.role = Some(TerminalRole::Supply),
            1 => r.voltage_mv = Some(24001),
            _ => r.current_ma = Some(1001),
        }
        assert!(matches!(
            p.set_cable_part_state(cable(1), s),
            Err(ModelError::CablePart(CablePartError::Incompatible(_)))
        ));
        assert_eq!(p, before);
    }
    let mut physical = p.conductor(wire(1)).unwrap().physical().clone();
    physical.nominal_area = Some(NominalArea::parse_mm2("1.5").unwrap());
    assert!(p.set_conductor_physical(wire(1), physical).is_err());
    assert_eq!(p, before);
    let property = p.set_property(
        ObjectRef::Conductor(wire(1)),
        PropertyId::NominalArea,
        PropertyValue::OptionalArea(None),
    );
    assert!(property.is_err());
    assert_eq!(p, before);
    let mut physical = p.conductor(wire(1)).unwrap().physical().clone();
    physical.colours = Some(PhysicalColours::new(vec!["green".into()]).unwrap());
    p.set_conductor_physical(wire(1), physical).unwrap();
    assert!(
        p.cable_part_findings(cable(1), &state())
            .unwrap()
            .is_empty()
    );
}
#[test]
fn construction_checks_pair_mapping_screen_multiplicity_and_preserves_bonds() {
    let mut p = selected();
    let original = p.clone();
    assert!(
        p.set_cable_structure(cable(1), CableStructure::default())
            .is_err()
    );
    assert_eq!(p, original);
    let old = structure();
    let fewer = CableStructure::new(
        old.pairs().cloned(),
        old.shields().take(1).cloned(),
        old.bonds().cloned(),
    )
    .unwrap();
    assert!(p.set_cable_structure(cable(1), fewer).is_err());
    assert_eq!(p, original);
    let wrong_pair = CableStructure::new(
        [CablePair::new(PairId::new(1).unwrap(), [wire(1), wire(3)]).unwrap()],
        old.shields().cloned(),
        old.bonds().cloned(),
    )
    .unwrap();
    assert!(p.set_cable_structure(cable(1), wrong_pair).is_err());
    assert_eq!(p, original);
    let bond_only = CableStructure::new(old.pairs().cloned(), old.shields().cloned(), []).unwrap();
    p.set_cable_structure(cable(1), bond_only).unwrap();
    assert!(
        p.cable_part_findings(cable(1), &state())
            .unwrap()
            .is_empty()
    );
    assert_eq!(p.cable(cable(1)).unwrap().structure().bonds().len(), 0);
    assert_eq!(old.bonds().len(), 2);
}
#[test]
fn unknowns_are_explicit_retained_and_current_exports_are_revision_guarded() {
    let mut p = selected();
    let mut c = part().content().clone();
    c.reference.revision = ManufacturerPartRevisionId::new(2).unwrap();
    c.construction = None;
    c.cores[0].max_current_ma = None;
    c.cores[0].nominal_area = None;
    p.insert_cable_part(Arc::new(CablePart::new(c.clone()).unwrap()))
        .unwrap();
    let mut s = state();
    s.assignment.as_mut().unwrap().part = c.reference;
    assert!(matches!(
        p.set_cable_part_state(cable(1), s.clone()),
        Err(ModelError::CablePart(CablePartError::Unverified(_)))
    ));
    s.assignment.as_mut().unwrap().allow_unverified = true;
    p.set_cable_part_state(cable(1), s).unwrap();
    let mut session = Session::new(p);
    let r = CableBomReport::from_session(&session).unwrap();
    assert_eq!(r.rows().len(), 2);
    assert_eq!(r.rows()[0].status, CablePartStatus::Unverified);
    assert_eq!(r.rows()[0].findings.len(), 3);
    assert_eq!(r.rows()[1].status, CablePartStatus::Unassigned);
    assert!(r.rows()[1].cores.is_empty());
    assert_eq!(r.quantities()[&c.reference], 1);
    assert_eq!(r.quantities().len(), 1);
    let inventory = encode_current_cable_bom_csv(&session, &r).unwrap();
    assert!(inventory.contains("\"Fictional, \"\"cable\"\" maker\""));
    assert!(inventory.contains("ConstructionUnknown"));
    let cores = encode_current_cable_part_cores_csv(&session, &r).unwrap();
    assert_eq!(cores.lines().count(), 5);
    assert!(
        cores
            .lines()
            .next()
            .unwrap()
            .contains("\"part_id\",\"part_revision\"")
    );
    for line in cores
        .lines()
        .skip(1)
        .filter(|line| line.starts_with("\"core\""))
    {
        let cells = line.split(',').collect::<Vec<_>>();
        assert_eq!(cells[8], format!("\"{}\"", c.reference.definition));
        assert_eq!(cells[9], format!("\"{}\"", c.reference.revision));
        assert_eq!(cells.len(), 14);
    }
    assert_eq!(cores.lines().last().unwrap().split(',').count(), 14);
    assert!(cores.contains("\"empty_cable\""));
    assert!(cores.contains("\"750000\""));
    session
        .execute(
            session.revision(),
            Command::CablePartState {
                cable: cable(1),
                state: CablePartState::default(),
            },
        )
        .unwrap();
    session.undo(session.revision()).unwrap();
    assert!(!r.is_current(&session));
    assert!(encode_current_cable_bom_csv(&session, &r).is_err());
    assert!(encode_current_cable_part_cores_csv(&session, &r).is_err());
    assert_eq!(encode_cable_bom_csv(&r), inventory);
    assert_eq!(encode_cable_part_cores_csv(&r), cores);
    assert!(!r.is_current(&Session::new(session.project().clone())));
}
#[test]
fn atomic_membership_edits_cannot_orphan_selected_maps_and_unassignment_retains_requirements() {
    let mut p = selected();
    let before = p.clone();
    let changed = Cable::new(
        cable(1),
        "C1",
        CableEndpoint::Device(DeviceId::new(1).unwrap()),
        CableEndpoint::Device(DeviceId::new(2).unwrap()),
        [wire(1), wire(2), wire(3), wire(4)],
    )
    .unwrap()
    .with_structure(structure())
    .unwrap();
    assert!(
        p.replace_cables(BTreeMap::from([(cable(1), Some(changed))]))
            .is_err()
    );
    assert_eq!(p, before);
    assert!(
        p.replace_cables(BTreeMap::from([(cable(1), None)]))
            .is_err()
    );
    assert_eq!(p, before);
    let mut s = state();
    s.assignment = None;
    p.set_cable_part_state(cable(1), s.clone()).unwrap();
    p.remove_cable_part(reference()).unwrap();
    assert_eq!(p.cable_part_state(cable(1)), Some(&s));
    assert!(p.remove_cable(cable(1)).is_err());
    p.set_cable_part_state(cable(1), CablePartState::default())
        .unwrap();
    p.remove_cable(cable(1)).unwrap();
    assert_eq!(p.conductors().count(), 4);
}
#[test]
fn late_failure_rolls_back_catalog_state_and_checkpoint_then_exact_undo_restores_physical_intent() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(project(), JsonFile::new(dir.path().join("p.json")));
    d.save().unwrap();
    let before = d.session().project().clone();
    let revision = d.session().revision();
    let mut changed = part().content().clone();
    changed.order_code = "CONFLICT".into();
    assert!(
        d.execute_batch(
            revision,
            vec![
                Command::InsertCablePart(part()),
                Command::CablePartState {
                    cable: cable(1),
                    state: state()
                },
                Command::InsertCablePart(Arc::new(CablePart::new(changed).unwrap()))
            ]
        )
        .is_err()
    );
    assert_eq!(d.session().project(), &before);
    assert_eq!(d.session().revision(), revision);
    assert!(!d.session().is_dirty());
    assert_eq!(d.session().undo_len(), 0);
    preview_cable_part(d.session(), Some(part()), cable(1), state())
        .unwrap()
        .commit(&mut d)
        .unwrap();
    let selected = d.session().project().clone();
    let mut physical = selected.conductor(wire(1)).unwrap().physical().clone();
    physical.nominal_area = Some(NominalArea::parse_mm2("1.5").unwrap());
    d.execute_batch(
        d.session().revision(),
        vec![
            Command::CablePartState {
                cable: cable(1),
                state: CablePartState::default(),
            },
            Command::SetProperty {
                target: ObjectRef::Conductor(wire(1)),
                property: PropertyId::NominalArea,
                value: PropertyValue::OptionalArea(physical.nominal_area),
            },
        ],
    )
    .unwrap();
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &selected);
}
#[test]
fn pinned_cables_require_make_local_and_sources_can_bundle_immutable_parts() {
    let root = SubsystemId::new(1).unwrap();
    let r = DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(1).unwrap(),
    );
    let original = project();
    let mut source = Project::new(ProjectId::new(9).unwrap());
    source
        .insert_subsystem(Subsystem::new(root, "Cable module", None).unwrap())
        .unwrap();
    for d in original.devices() {
        source.insert_device(d.clone().in_subsystem(root)).unwrap();
    }
    for c in original.conductors().filter(|c| c.id() != wire(4)) {
        source.insert_conductor(c.clone()).unwrap();
    }
    source
        .insert_cable(original.cable(cable(1)).unwrap().clone())
        .unwrap();
    let frozen = Arc::new(SubsystemRevision::new(r, root, source.clone()).unwrap());
    source.insert_cable_part(part()).unwrap();
    assert!(SubsystemRevision::new(r, root, source).is_ok());
    let mut p = Project::new(ProjectId::new(8).unwrap());
    p.insert_definition(frozen.clone()).unwrap();
    p.insert_cable_part(part()).unwrap();
    let ids = RandomIds::instance_ids(&frozen, InstanceLimits::default()).unwrap();
    let actual_root = ids.subsystems[&root];
    let actual_cable = ids.cables[&cable(1)];
    let mut s = state();
    s.requirements = s
        .requirements
        .into_iter()
        .map(|(id, r)| (ids.conductors[&id], r))
        .collect();
    for id in s.assignment.as_mut().unwrap().cores.values_mut() {
        *id = ids.conductors[id];
    }
    let mut session = Session::new(p);
    session
        .execute_batch(
            session.revision(),
            instance_commands(
                session.project(),
                r,
                ids,
                None,
                "Placed",
                InstanceLimits::default(),
            )
            .unwrap(),
        )
        .unwrap();
    let pinned = session.project().clone();
    let binding = pinned.instance(actual_root).unwrap().clone();
    assert!(
        session
            .execute(
                session.revision(),
                Command::CablePartState {
                    cable: actual_cable,
                    state: s.clone()
                }
            )
            .is_err()
    );
    assert_eq!(session.project(), &pinned);
    session
        .execute_batch(
            session.revision(),
            vec![
                Command::DetachInstance(actual_root),
                Command::CablePartState {
                    cable: actual_cable,
                    state: s,
                },
            ],
        )
        .unwrap();
    let local = session.project().clone();
    assert_eq!(local.local_origin(actual_root), Some(&binding));
    assert!(
        session
            .execute(
                session.revision(),
                Command::SetInstanceState {
                    root: actual_root,
                    state: InstanceState::Pinned(binding)
                }
            )
            .is_err()
    );
    assert_eq!(session.project(), &local);
    assert_eq!(
        decode_project(&encode_project(&local).unwrap()).unwrap(),
        local
    );
    session.undo(session.revision()).unwrap();
    assert_eq!(session.project(), &pinned);
    session.redo(session.revision()).unwrap();
    assert_eq!(session.project(), &local);
}
#[test]
fn compatibility_follows_explicit_core_maps_for_asymmetric_roles_and_screen_coverage() {
    let mut p = project();
    let old = structure();
    p.set_cable_structure(
        cable(1),
        CableStructure::new(
            old.pairs().cloned(),
            [
                CableShield::new(ShieldId::new(1).unwrap(), [wire(2), wire(3)]).unwrap(),
                CableShield::new(ShieldId::new(2).unwrap(), [wire(1), wire(2), wire(3)]).unwrap(),
            ],
            old.bonds().cloned(),
        )
        .unwrap(),
    )
    .unwrap();
    let mut declaration = part().content().clone();
    declaration.cores[0].roles = [TerminalRole::Supply].into();
    declaration.cores[1].roles = [TerminalRole::Return].into();
    declaration.cores[2].roles = [TerminalRole::Passive].into();
    declaration.construction.as_mut().unwrap().screens = vec![
        [core(101), core(103)].into(),
        [core(101), core(102), core(103)].into(),
    ];
    p.insert_cable_part(Arc::new(CablePart::new(declaration).unwrap()))
        .unwrap();
    let mut s = state();
    s.requirements.get_mut(&wire(1)).unwrap().role = Some(TerminalRole::Return);
    s.requirements.get_mut(&wire(2)).unwrap().role = Some(TerminalRole::Supply);
    s.requirements.get_mut(&wire(3)).unwrap().role = Some(TerminalRole::Passive);
    p.set_cable_part_state(cable(1), s.clone()).unwrap();
    let before = p.clone();
    let a = s.assignment.as_mut().unwrap();
    a.cores.insert(core(101), wire(1));
    a.cores.insert(core(102), wire(2));
    let findings = p.cable_part_findings(cable(1), &s).unwrap();
    assert!(
        findings
            .iter()
            .any(|f| f.code == CablePartFindingCode::RoleMismatch)
    );
    assert!(
        findings
            .iter()
            .any(|f| f.code == CablePartFindingCode::ScreenMismatch)
    );
    assert!(p.set_cable_part_state(cable(1), s).is_err());
    assert_eq!(p, before);
}
