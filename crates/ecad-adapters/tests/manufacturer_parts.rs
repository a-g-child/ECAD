//! Fictional declarations exercise explicit maps, compatibility, history and strict offline storage.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde_json::{Value, json};
use std::sync::Arc;
#[path = "support/manufacturer_part_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn explicit_reordered_map_and_spare_leave_electrical_identities_untouched() {
    let p = project();
    let before = ConnectionReport::from_session(&Session::new(p.clone()));
    let mut s = Session::new(p.clone());
    s.execute_batch(
        s.revision(),
        vec![
            Command::InsertManufacturerPart(part()),
            Command::DevicePartState {
                device: device(),
                state: state(),
            },
        ],
    )
    .unwrap();
    s.project().validate().unwrap();
    let report = ConnectionReport::from_session(&s);
    assert_eq!(
        report.devices().collect::<Vec<_>>(),
        before.devices().collect::<Vec<_>>()
    );
    assert_eq!(
        report.terminals().collect::<Vec<_>>(),
        before.terminals().collect::<Vec<_>>()
    );
    assert_eq!(
        DeviceBomReport::from_session(&s).unwrap().rows()[0].status,
        DevicePartStatus::CheckedDeclarations
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &p);
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &selected());
}
#[test]
fn roles_ratings_kind_and_interface_fail_even_with_acknowledgement() {
    let mut p = selected();
    let before = p.clone();
    for edit in 0..5 {
        let mut x = state();
        x.assignment.as_mut().unwrap().allow_unverified = true;
        match edit {
            0 => x.requirements.kind = Some(PartKind::Device),
            1 => x.requirements.interface.as_mut().unwrap().keying = "B".into(),
            2 => {
                x.requirements.terminals.get_mut(&terminal(1)).unwrap().role =
                    Some(TerminalRole::Supply)
            }
            3 => {
                x.requirements
                    .terminals
                    .get_mut(&terminal(1))
                    .unwrap()
                    .voltage_mv = Some(24001)
            }
            _ => {
                x.requirements
                    .terminals
                    .get_mut(&terminal(1))
                    .unwrap()
                    .current_ma = Some(1001)
            }
        }
        assert!(p.set_device_part_state(device(), x).is_err());
        assert_eq!(p, before);
    }
}
#[test]
fn unknowns_need_explicit_acceptance_and_remain_unverified_in_bom_and_csv() {
    let mut p = selected();
    let mut x = state();
    x.requirements.terminals.clear();
    assert!(matches!(
        p.set_device_part_state(device(), x.clone()),
        Err(ModelError::Part(PartError::Unverified(_)))
    ));
    x.assignment.as_mut().unwrap().allow_unverified = true;
    p.set_device_part_state(device(), x).unwrap();
    let mut s = Session::new(p);
    let r = DeviceBomReport::from_session(&s).unwrap();
    assert_eq!(r.rows().len(), 2);
    assert_eq!(r.quantities()[&reference()], 1);
    assert_eq!(r.rows()[0].status, DevicePartStatus::Unverified);
    assert_eq!(r.rows()[0].findings.len(), 6);
    assert_eq!(r.rows()[1].status, DevicePartStatus::Unassigned);
    let csv = encode_current_device_bom_csv(&s, &r).unwrap();
    assert!(csv.contains("\"Fictional, \"\"test\"\" maker\""));
    assert!(csv.contains("RoleUnknown"));
    s.execute(
        s.revision(),
        Command::DevicePartState {
            device: device(),
            state: DevicePartState::default(),
        },
    )
    .unwrap();
    s.undo(s.revision()).unwrap();
    assert!(!r.is_current(&s));
    assert!(encode_current_device_bom_csv(&s, &r).is_err());
    assert_eq!(encode_device_bom_csv(&r), csv);
    assert!(!r.is_current(&Session::new(s.project().clone())));
}
#[test]
fn partial_duplicate_foreign_and_unknown_contact_maps_reject_atomically() {
    let mut p = selected();
    let before = p.clone();
    for edit in 0..5 {
        let mut x = state();
        let m = &mut x.assignment.as_mut().unwrap().terminals;
        match edit {
            0 => {
                m.remove(&contact(103));
            }
            1 => {
                m.insert(contact(101), Some(terminal(1)));
            }
            2 => {
                m.insert(contact(101), Some(terminal(999)));
            }
            3 => {
                m.insert(contact(101), None);
            }
            _ => {
                m.remove(&contact(103));
                m.insert(contact(999), None);
            }
        }
        assert!(p.set_device_part_state(device(), x).is_err());
        assert_eq!(p, before);
    }
    assert!(p.remove_device(device()).is_err());
    assert!(p.remove_manufacturer_part(reference()).is_err());
    assert_eq!(p, before);
}
#[test]
fn immutable_sources_and_failed_late_batch_restore_exact_history() {
    let p = project();
    let mut s = Session::new(p.clone());
    let mut changed = part().content().clone();
    changed.order_code = "DIFFERENT".into();
    assert!(
        s.execute_batch(
            s.revision(),
            vec![
                Command::InsertManufacturerPart(part()),
                Command::DevicePartState {
                    device: device(),
                    state: state()
                },
                Command::InsertManufacturerPart(Arc::new(ManufacturerPart::new(changed).unwrap()))
            ]
        )
        .is_err()
    );
    assert_eq!(s.project(), &p);
    assert_eq!(s.undo_len(), 0);
    let mut p = selected();
    let requirements = state().requirements;
    p.set_device_part_state(
        device(),
        DevicePartState {
            requirements: requirements.clone(),
            assignment: None,
        },
    )
    .unwrap();
    assert_eq!(
        p.device_part_state(device()).unwrap().requirements,
        requirements
    );
    p.remove_manufacturer_part(reference()).unwrap();
    assert_eq!(p.manufacturer_parts().len(), 0);
}
#[test]
fn closed_preview_is_transient_commits_exactly_and_rejects_stale_revision() {
    let dir = tempfile::tempdir().unwrap();
    let p = project();
    let mut d = Document::new(p.clone(), JsonFile::new(dir.path().join("p.json")));
    let preview = preview_device_part(d.session(), Some(part()), device(), state()).unwrap();
    assert_eq!(d.session().project(), &p);
    assert_eq!(preview.candidate(), &selected());
    preview.clone().commit(&mut d).unwrap();
    d.undo(d.session().revision()).unwrap();
    assert!(preview.commit(&mut d).is_err());
    assert_eq!(d.session().project(), &p);
    preview_device_part(d.session(), Some(part()), device(), state())
        .unwrap()
        .commit(&mut d)
        .unwrap();
    d.save().unwrap();
    let reopened = Document::open(JsonFile::new(dir.path().join("p.json"))).unwrap();
    assert_eq!(reopened.session().project(), &selected());
}
#[test]
fn strict_v29_roundtrip_old_bytes_and_malformed_envelopes() {
    let old = encode_project(&project()).unwrap();
    assert_eq!(encode_project(&decode_project(&old).unwrap()).unwrap(), old);
    let text = encode_project(&selected()).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 29);
    assert_eq!(
        encode_project(&decode_project(&text).unwrap()).unwrap(),
        text
    );
    for version in [1, 12, 28, 32] {
        let mut v = raw.clone();
        v["schema_version"] = json!(version);
        assert!(decode_project(&v.to_string()).is_err());
    }
    for edit in 0..7 {
        let mut v = raw.clone();
        let m = &mut v["manufacturer_parts"];
        match edit {
            0 => *m = Value::Null,
            1 => m["extra"] = json!(true),
            2 => {
                let x = m["sources"][0].clone();
                m["sources"].as_array_mut().unwrap().push(x);
            }
            3 => m["sources"][0]["terminals"][0]["max_current_ma"] = json!(1000),
            4 => m["sources"][0]["terminals"][0]["max_current_ma"] = json!("0"),
            5 => m["sources"][0]["terminals"][0]["roles"] = json!(["signal", "signal"]),
            _ => {
                let x = m["devices"][0].clone();
                m["devices"].as_array_mut().unwrap().push(x);
            }
        }
        assert!(
            decode_project(&v.to_string()).is_err(),
            "accepted edit {edit}"
        );
    }
    let mut old: Value = serde_json::from_str(&old).unwrap();
    old["manufacturer_parts"] = Value::Null;
    assert!(decode_project(&old.to_string()).is_err());
}
#[test]
fn exact_integer_limits_missing_capacity_and_reusable_source_boundaries() {
    let mut c = part().content().clone();
    for t in &mut c.terminals {
        t.max_voltage_mv = Some(u64::MAX);
    }
    let mut p = project();
    p.insert_manufacturer_part(Arc::new(ManufacturerPart::new(c.clone()).unwrap()))
        .unwrap();
    let mut x = state();
    x.requirements
        .terminals
        .get_mut(&terminal(1))
        .unwrap()
        .voltage_mv = Some(u64::MAX);
    p.set_device_part_state(device(), x).unwrap();
    assert_eq!(decode_project(&encode_project(&p).unwrap()).unwrap(), p);
    c.reference.revision = ManufacturerPartRevisionId::new(2).unwrap();
    c.terminals[0].max_current_ma = None;
    p.insert_manufacturer_part(Arc::new(ManufacturerPart::new(c.clone()).unwrap()))
        .unwrap();
    let mut x = state();
    x.assignment.as_mut().unwrap().part = c.reference;
    assert!(matches!(
        p.set_device_part_state(device(), x.clone()),
        Err(ModelError::Part(PartError::Unverified(_)))
    ));
    x.assignment.as_mut().unwrap().allow_unverified = true;
    p.set_device_part_state(device(), x).unwrap();
    let root = SubsystemId::new(1).unwrap();
    let mut source = Project::new(ProjectId::new(10).unwrap());
    source
        .insert_subsystem(Subsystem::new(root, "Source", None).unwrap())
        .unwrap();
    source.insert_manufacturer_part(part()).unwrap();
    assert!(
        SubsystemRevision::new(
            DefinitionRef::new(
                DefinitionId::new(1).unwrap(),
                DefinitionRevisionId::new(1).unwrap()
            ),
            root,
            source
        )
        .is_ok()
    );
}
#[test]
fn pinned_occurrences_require_make_local_and_exact_undo_restores_ownership() {
    let root = SubsystemId::new(1).unwrap();
    let source_ref = DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(1).unwrap(),
    );
    let mut source = Project::new(ProjectId::new(10).unwrap());
    source
        .insert_subsystem(Subsystem::new(root, "Module", None).unwrap())
        .unwrap();
    source
        .insert_device(
            Device::new(
                device(),
                "-X1",
                [
                    Terminal::new(terminal(1), "B").unwrap(),
                    Terminal::new(terminal(2), "A").unwrap(),
                ],
            )
            .unwrap()
            .in_subsystem(root),
        )
        .unwrap();
    let source = Arc::new(SubsystemRevision::new(source_ref, root, source).unwrap());
    let mut p = Project::new(ProjectId::new(1).unwrap());
    p.insert_definition(source.clone()).unwrap();
    p.insert_manufacturer_part(part()).unwrap();
    let ids = RandomIds::instance_ids(&source, InstanceLimits::default()).unwrap();
    let placed_root = ids.subsystems[&root];
    let placed_device = ids.devices[&device()];
    let mut x = state();
    x.requirements.terminals = x
        .requirements
        .terminals
        .into_iter()
        .map(|(t, r)| (ids.terminals[&t], r))
        .collect();
    for t in x
        .assignment
        .as_mut()
        .unwrap()
        .terminals
        .values_mut()
        .flatten()
    {
        *t = ids.terminals[t];
    }
    let mut s = Session::new(p);
    s.execute_batch(
        s.revision(),
        instance_commands(
            s.project(),
            source_ref,
            ids,
            None,
            "Placed",
            InstanceLimits::default(),
        )
        .unwrap(),
    )
    .unwrap();
    let pinned = s.project().clone();
    let binding = s.project().instance(placed_root).unwrap().clone();
    assert!(
        s.execute(
            s.revision(),
            Command::DevicePartState {
                device: placed_device,
                state: x.clone()
            }
        )
        .is_err()
    );
    assert_eq!(s.project(), &pinned);
    s.execute_batch(
        s.revision(),
        vec![
            Command::DetachInstance(placed_root),
            Command::DevicePartState {
                device: placed_device,
                state: x,
            },
        ],
    )
    .unwrap();
    assert_eq!(s.project().local_origin(placed_root), Some(&binding));
    let local = s.project().clone();
    assert!(
        s.execute(
            s.revision(),
            Command::SetInstanceState {
                root: placed_root,
                state: InstanceState::Pinned(binding)
            }
        )
        .is_err()
    );
    assert_eq!(s.project(), &local);
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        local
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &pinned);
    s.project().validate().unwrap();
    s.redo(s.revision()).unwrap();
    assert_eq!(s.project(), &local);
}
#[test]
fn assignments_preserve_live_label_membership_and_unused_sources_do_not_add_bom_rows() {
    #[path = "support/connection_label_fixture.rs"]
    mod labels;
    let mut p = labels::fixture();
    let original =
        ConnectionLabelReport::from_session(&Session::new(p.clone()), labels::label_id()).unwrap();
    let mut c = part().content().clone();
    c.terminals = (1..=7)
        .map(|n| PartTerminal {
            id: contact(n + 100),
            designation: format!("M{n}"),
            roles: [TerminalRole::Signal].into(),
            max_voltage_mv: None,
            max_current_ma: None,
        })
        .collect();
    p.insert_manufacturer_part(Arc::new(ManufacturerPart::new(c.clone()).unwrap()))
        .unwrap();
    c.reference.revision = ManufacturerPartRevisionId::new(2).unwrap();
    p.insert_manufacturer_part(Arc::new(ManufacturerPart::new(c).unwrap()))
        .unwrap();
    p.set_device_part_state(
        device(),
        DevicePartState {
            requirements: Default::default(),
            assignment: Some(PartAssignment {
                selection_only: false,
                part: reference(),
                terminals: (1..=7)
                    .map(|n| (contact(n + 100), Some(labels::terminal(n))))
                    .collect(),
                allow_unverified: true,
            }),
        },
    )
    .unwrap();
    let s = Session::new(p);
    let after = ConnectionLabelReport::from_session(&s, labels::label_id()).unwrap();
    assert_eq!(after.contacts, original.contacts);
    assert_eq!(after.representation, original.representation);
    assert_eq!(after.profile, original.profile);
    let r = DeviceBomReport::from_session(&s).unwrap();
    assert_eq!(r.rows().len(), 2);
    assert_eq!(r.quantities().len(), 1);
    assert_eq!(r.quantities()[&reference()], 1);
}

#[test]
fn structural_evidence_is_localized_atomic_and_restored_by_legacy_state_undo() {
    use std::collections::BTreeMap;
    let mut p = selected();
    let symbol = Arc::new(
        SymbolRevision::generic_two_pin(
            SymbolRef {
                definition: SymbolDefinitionId::new(90).unwrap(),
                revision: SymbolRevisionId::new(91).unwrap(),
            },
            [SymbolPinId::new(92).unwrap(), SymbolPinId::new(93).unwrap()],
        )
        .unwrap(),
    );
    p.insert_symbol_revision(symbol.clone()).unwrap();
    let mapping = OccurrencePartMapping {
        mapping: SymbolPartMapping {
            mode: MappingMode::Custom,
            symbol: symbol.reference(),
            part: reference(),
            links: BTreeMap::from([
                (
                    SymbolPinId::new(92).unwrap(),
                    PartConnectionRef::Terminal(contact(101)),
                ),
                (
                    SymbolPinId::new(93).unwrap(),
                    PartConnectionRef::Terminal(contact(102)),
                ),
            ]),
        },
        connections: (101..=103)
            .map(|n| {
                (
                    PartConnectionRef::Terminal(contact(n)),
                    PartReferenceBinding {
                        reference: format!("P{n}"),
                        terminal: state().assignment.unwrap().terminals[&contact(n)],
                    },
                )
            })
            .collect(),
    };
    p.set_device_part_choice(device(), state(), Some(mapping.clone()))
        .unwrap();
    let before = p.clone();
    assert!(p.remove_symbol_revision(symbol.reference()).is_err());
    let mut incompatible = state();
    incompatible
        .requirements
        .terminals
        .get_mut(&terminal(1))
        .unwrap()
        .voltage_mv = Some(24001);
    assert!(
        p.set_device_part_choice(device(), incompatible, Some(mapping.clone()))
            .is_err()
    );
    assert_eq!(p, before);
    let mut bad = mapping.clone();
    bad.connections
        .get_mut(&PartConnectionRef::Terminal(contact(102)))
        .unwrap()
        .terminal = Some(terminal(2));
    assert!(
        p.set_device_part_choice(device(), state(), Some(bad))
            .is_err()
    );
    assert_eq!(p, before);
    let mut s = Session::new(p);
    let clear = Command::DevicePartState {
        device: device(),
        state: DevicePartState::default(),
    };
    assert!(
        s.execute_batch(
            s.revision(),
            vec![
                clear.clone(),
                Command::RemoveManufacturerPart(ManufacturerPartRef {
                    definition: ManufacturerPartId::new(99).unwrap(),
                    revision: ManufacturerPartRevisionId::new(99).unwrap()
                })
            ]
        )
        .is_err()
    );
    assert_eq!(s.project(), &before);
    s.execute(s.revision(), clear).unwrap();
    assert!(s.project().part_reference_mapping(device()).is_none());
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
    s.redo(s.revision()).unwrap();
    assert!(s.project().part_reference_mapping(device()).is_none());
}
