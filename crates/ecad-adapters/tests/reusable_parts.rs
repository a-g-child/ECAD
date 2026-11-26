//! Part-bearing electrical source instantiation, adoption, ownership and strict offline storage.
#[path = "support/reusable_part_fixture.rs"]
mod fixture;
use ecad_adapters::{
    JsonFile, RandomIds, decode_library, decode_project, encode_library, encode_project,
};
use ecad_app::{Command, Session, instance_commands};
use ecad_domain::*;
use fixture::*;
use serde_json::{Value, json};
use std::{num::NonZeroUsize, sync::Arc};

#[test]
fn instantiation_maps_only_real_identities_and_counts_occurrences_once() {
    let (s, a, b) = setup();
    for binding in [&a, &b] {
        let ids = binding.ids();
        let ds = s
            .project()
            .device_part_state(ids.devices[&DeviceId::new(1).unwrap()])
            .unwrap();
        assert_eq!(
            ds.assignment.as_ref().unwrap().terminals[&device::contact(101)],
            Some(ids.terminals[&cable::terminal(12)])
        );
        assert_eq!(
            ds.assignment.as_ref().unwrap().terminals[&device::contact(104)],
            None
        );
        assert!(
            ds.requirements
                .terminals
                .contains_key(&ids.terminals[&cable::terminal(11)])
        );
        let cs = s
            .project()
            .cable_part_state(ids.cables[&cable::cable(1)])
            .unwrap();
        assert_eq!(
            cs.assignment.as_ref().unwrap().cores[&cable::core(101)],
            ids.conductors[&cable::wire(2)]
        );
        assert!(
            cs.requirements
                .contains_key(&ids.conductors[&cable::wire(3)])
        );
        let spare = s
            .project()
            .conductor(ids.conductors[&cable::wire(3)])
            .unwrap();
        assert_eq!(spare.endpoint(End::A), None);
        assert_eq!(spare.endpoint(End::B), None);
        assert_eq!(
            s.project()
                .conductor(ids.conductors[&cable::wire(1)])
                .unwrap()
                .physical(),
            cable::project()
                .conductor(cable::wire(1))
                .unwrap()
                .physical()
        );
    }
    assert_ne!(a.ids().devices, b.ids().devices);
    assert_eq!(s.project().manufacturer_parts().len(), 1);
    assert_eq!(s.project().cable_parts().len(), 1);
    assert_eq!(
        ecad_app::DeviceBomReport::from_session(&s)
            .unwrap()
            .rows()
            .len(),
        4
    );
    assert_eq!(
        ecad_app::CableBomReport::from_session(&s)
            .unwrap()
            .rows()
            .len(),
        4
    );
    s.project().validate().unwrap();
}

#[test]
fn explicit_adoption_updates_one_pin_and_restores_exact_catalogue_history() {
    let (mut s, a, b) = setup();
    let before = s.project().clone();
    let r = s.revision();
    let p = plan(&s, &a, 2);
    assert!(
        p.changes
            .device_part_states
            .modified
            .contains(&DeviceId::new(1).unwrap())
    );
    assert!(
        p.changes
            .cable_part_states
            .modified
            .contains(&cable::cable(1))
    );
    assert_eq!(p.changes.manufacturer_parts.added.len(), 1);
    assert_eq!(p.changes.cable_parts.removed.len(), 1);
    assert_eq!(s.project(), &before);
    s.execute(r, p.command).unwrap();
    let after = s.project().clone();
    assert_eq!(after.instance(a.root()).unwrap().ids(), a.ids());
    assert_eq!(after.instance(b.root()), Some(&b));
    assert_eq!(after.cable_part_states().len(), 2);
    assert_eq!(after.manufacturer_parts().len(), 2);
    let directory = tempfile::tempdir().unwrap();
    let store = JsonFile::new(directory.path().join("adopted.json"));
    s.save(&store).unwrap();
    assert_eq!(Session::open(&store).unwrap().project(), &after);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &after);
    assert!(!s.is_dirty());
}

#[test]
fn adoption_retains_preexisting_sources_and_removes_only_owned_state() {
    let (mut s, a, b) = setup();
    for p in revision(2, true).content().manufacturer_parts() {
        s.execute(s.revision(), Command::InsertManufacturerPart(p.clone()))
            .unwrap();
    }
    for p in revision(2, true).content().cable_parts() {
        s.execute(s.revision(), Command::InsertCablePart(p.clone()))
            .unwrap();
    }
    let before = s.project().clone();
    let p = plan(&s, &a, 2);
    s.execute(s.revision(), p.command).unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    let p = plan(&s, &a, 3);
    s.execute(s.revision(), p.command).unwrap();
    assert!(
        s.project()
            .device_part_state(a.ids().devices[&DeviceId::new(1).unwrap()])
            .is_none()
    );
    assert!(
        s.project()
            .cable_part_state(a.ids().cables[&cable::cable(1)])
            .is_none()
    );
    assert!(
        s.project()
            .cable_part_state(b.ids().cables[&cable::cable(1)])
            .is_some()
    );
    assert_eq!(s.project().manufacturer_parts().len(), 2);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
}

#[test]
fn late_failure_stale_plans_and_make_local_preserve_exact_state() {
    let (mut s, a, _) = setup();
    let before = s.project().clone();
    let r = s.revision();
    let p = plan(&s, &a, 2);
    assert!(
        s.execute_batch(
            r,
            vec![
                p.command,
                Command::RemoveDevice(DeviceId::new(999).unwrap())
            ]
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), r);
    let stale = plan(&s, &a, 2);
    let p = plan(&s, &a, 3);
    s.execute(r, p.command).unwrap();
    assert!(s.execute(r, stale.command.clone()).is_err());
    let current = s.project().clone();
    assert!(s.execute(s.revision(), stale.command).is_err());
    assert_eq!(s.project(), &current);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    let device = a.ids().devices[&DeviceId::new(1).unwrap()];
    assert!(
        s.execute(
            s.revision(),
            Command::DevicePartState {
                device,
                state: DevicePartState::default()
            }
        )
        .is_err()
    );
    s.execute(s.revision(), Command::DetachInstance(a.root()))
        .unwrap();
    s.execute(
        s.revision(),
        Command::DevicePartState {
            device,
            state: DevicePartState::default(),
        },
    )
    .unwrap();
    assert!(
        s.execute(s.revision(), Command::BindInstance(a.clone()))
            .is_err()
    );
    s.undo(s.revision()).unwrap();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
}

#[test]
fn part_bearing_project_library_and_body_versions_are_strict_and_offline() {
    let (s, _, _) = setup();
    let text = encode_project(s.project()).unwrap();
    assert_eq!(decode_project(&text).unwrap(), *s.project());
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 31);
    assert_eq!(raw["definitions"][0]["body"]["schema_version"], 9);
    for v in [29, 30, 32] {
        let mut bad = raw.clone();
        bad["schema_version"] = json!(v);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    for v in [8, 10] {
        let mut bad = raw.clone();
        bad["definitions"][0]["body"]["schema_version"] = json!(v);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    for field in ["manufacturer_parts", "cable_parts"] {
        let mut bad = raw.clone();
        bad["definitions"][0]["body"][field] = Value::Null;
        assert!(decode_project(&bad.to_string()).is_err());
    }
    let mut library = SubsystemLibrary::default();
    library.publish(revision(1, true)).unwrap();
    library.publish(revision(2, true)).unwrap();
    library
        .set_recommended(source(1).definition(), Some(source(2)))
        .unwrap();
    assert_eq!(
        s.project()
            .instances()
            .filter(|b| b.source() == source(1))
            .count(),
        2
    );
    let text = encode_library(&library).unwrap();
    assert_eq!(decode_library(&text).unwrap(), library);
    let mut raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 7);
    raw["schema_version"] = json!(6);
    assert!(decode_library(&raw.to_string()).is_err());
}

#[test]
fn tampered_pins_and_missing_or_foreign_part_maps_reject_before_loading() {
    let (s, _, _) = setup();
    let raw: Value = serde_json::from_str(&encode_project(s.project()).unwrap()).unwrap();
    for field in ["manufacturer_parts", "cable_parts"] {
        let mut bad = raw.clone();
        bad.as_object_mut().unwrap().remove(field);
        assert!(decode_project(&bad.to_string()).is_err());
    }
    let mut bad = raw.clone();
    bad["manufacturer_parts"]["devices"][0]["requirements"][0]["current_ma"] = json!("1");
    assert!(decode_project(&bad.to_string()).is_err());
    let mut bad = raw.clone();
    bad["cable_parts"]["cables"][0]["requirements"][0]["current_ma"] = json!("1");
    assert!(decode_project(&bad.to_string()).is_err());
    let mut bad = raw.clone();
    bad["definitions"][0]["body"]["manufacturer_parts"]["devices"][0]["assignment"]["mapping"][0]
        ["terminal"] = json!(cable::terminal(999).to_string());
    assert!(decode_project(&bad.to_string()).is_err());
}

#[test]
fn nested_part_identity_conflicts_reject_in_both_directions_and_library_publication() {
    let r = revision(1, true);
    let mut other = body(1, true);
    let reference = device::reference();
    other
        .set_device_part_state(DeviceId::new(1).unwrap(), DevicePartState::default())
        .unwrap();
    other.remove_manufacturer_part(reference).unwrap();
    let mut content = device::part().content().clone();
    content.description = "Conflicting body".into();
    let conflicting = Arc::new(ManufacturerPart::new(content).unwrap());
    other.insert_manufacturer_part(conflicting.clone()).unwrap();
    let target = Arc::new(SubsystemRevision::new(source(2), root(), other).unwrap());
    let mut p = Project::new(ProjectId::new(90).unwrap());
    p.insert_definition(r.clone()).unwrap();
    let before = p.clone();
    assert!(p.insert_definition(target.clone()).is_err());
    assert!(p.insert_manufacturer_part(conflicting.clone()).is_err());
    assert_eq!(p, before);
    let mut cable_source = cable::part().content().clone();
    cable_source.reference = reference;
    assert!(
        p.insert_cable_part(Arc::new(CablePart::new(cable_source).unwrap()))
            .is_err()
    );
    assert_eq!(p, before);
    let mut p = Project::new(ProjectId::new(91).unwrap());
    p.insert_manufacturer_part(conflicting).unwrap();
    assert!(p.insert_definition(r.clone()).is_err());
    let mut library = SubsystemLibrary::default();
    library.publish(r).unwrap();
    let before = library.clone();
    assert!(matches!(
        library.publish(target),
        Err(LibraryError::PartConflict(_))
    ));
    assert_eq!(library, before);
}

#[test]
fn expansion_budget_includes_catalogues_and_failed_placement_restores_catalogues() {
    let r = revision(1, true);
    assert!(r.object_count() > revision(1, false).object_count());
    let limits = InstanceLimits {
        max_objects: NonZeroUsize::new(revision(1, false).object_count()).unwrap(),
    };
    assert!(RandomIds::instance_ids(&r, limits).is_err());
    let mut p = Project::new(ProjectId::new(94).unwrap());
    p.insert_definition(r.clone()).unwrap();
    let mut s = Session::new(p);
    let ids = RandomIds::instance_ids(&r, InstanceLimits::default()).unwrap();
    let mut commands = instance_commands(
        s.project(),
        source(1),
        ids,
        None,
        "Failed",
        InstanceLimits::default(),
    )
    .unwrap();
    commands.push(Command::RemoveDevice(DeviceId::new(999).unwrap()));
    let before = s.project().clone();
    let rev = s.revision();
    assert!(s.execute_batch(rev, commands).is_err());
    assert_eq!(s.project(), &before);
    assert_eq!(s.revision(), rev);
}

#[test]
fn requirements_only_and_acknowledged_unknown_source_states_remain_distinct() {
    let (mut s, a, _) = setup();
    let mut p = body(1, true);
    let d = DeviceId::new(1).unwrap();
    let c = cable::cable(1);
    let mut ds = p.device_part_state(d).unwrap().clone();
    ds.requirements = DevicePartRequirements::default();
    ds.assignment.as_mut().unwrap().allow_unverified = true;
    p.set_device_part_state(d, ds).unwrap();
    let mut cs = p.cable_part_state(c).unwrap().clone();
    cs.requirements.clear();
    cs.assignment.as_mut().unwrap().allow_unverified = true;
    p.set_cable_part_state(c, cs).unwrap();
    let unknown = Arc::new(SubsystemRevision::new(source(4), root(), p).unwrap());
    s.execute(s.revision(), Command::InsertDefinition(unknown))
        .unwrap();
    let before = s.project().clone();
    let p = plan(&s, &a, 4);
    s.execute(s.revision(), p.command).unwrap();
    let ds = s.project().device_part_state(a.ids().devices[&d]).unwrap();
    assert!(ds.assignment.as_ref().unwrap().allow_unverified);
    assert!(
        !s.project()
            .part_findings(a.ids().devices[&d], ds)
            .unwrap()
            .is_empty()
    );
    let cs = s.project().cable_part_state(a.ids().cables[&c]).unwrap();
    assert!(cs.assignment.as_ref().unwrap().allow_unverified);
    assert!(
        !s.project()
            .cable_part_findings(a.ids().cables[&c], cs)
            .unwrap()
            .is_empty()
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    let mut p = body(1, true);
    let mut ds = p.device_part_state(d).unwrap().clone();
    ds.assignment = None;
    p.set_device_part_state(d, ds).unwrap();
    let mut cs = p.cable_part_state(c).unwrap().clone();
    cs.assignment = None;
    p.set_cable_part_state(c, cs).unwrap();
    s.execute(
        s.revision(),
        Command::InsertDefinition(Arc::new(
            SubsystemRevision::new(source(5), root(), p).unwrap(),
        )),
    )
    .unwrap();
    let p = plan(&s, &a, 5);
    s.execute(s.revision(), p.command).unwrap();
    let cs = s.project().cable_part_state(a.ids().cables[&c]).unwrap();
    assert!(cs.assignment.is_none());
    assert_eq!(cs.requirements.len(), 3);
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
}

#[test]
fn removing_source_members_replaces_part_state_before_topology_and_restores_numbers() {
    let (mut s, a, _) = setup();
    let mut p = body(3, false);
    let c = p.cable(cable::cable(1)).unwrap();
    let replacement = Cable::new(
        c.id(),
        c.designation(),
        c.endpoint(End::A),
        c.endpoint(End::B),
        [cable::wire(1), cable::wire(2)],
    )
    .unwrap();
    p.replace_cables([(c.id(), Some(replacement))].into())
        .unwrap();
    p.remove_conductor(cable::wire(3)).unwrap();
    s.execute(
        s.revision(),
        Command::InsertDefinition(Arc::new(
            SubsystemRevision::new(source(4), root(), p).unwrap(),
        )),
    )
    .unwrap();
    let removed = a.ids().conductors[&cable::wire(3)];
    s.execute(
        s.revision(),
        Command::ReplaceWireNumbers([(removed, Some("Spare-3".into()))].into()),
    )
    .unwrap();
    let before = s.project().clone();
    let p = plan(&s, &a, 4);
    assert!(p.changes.conductors.removed.contains(&cable::wire(3)));
    s.execute(s.revision(), p.command).unwrap();
    assert!(s.project().conductor(removed).is_none());
    let after = s.project().clone();
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &after);
}
