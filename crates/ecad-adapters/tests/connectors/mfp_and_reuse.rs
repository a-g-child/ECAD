//! Source/library, procurement boundaries and reusable identity contracts.
use super::*;
#[test]
fn simple_mfp_assignments_preserve_contacts_and_never_claim_an_electrical_map() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let before = d.session().project().clone();
    let source = part_fixture::part();
    let device = DeviceId::new(1).unwrap();
    preview_device_part_choice(
        d.session(),
        Some(source.clone()),
        device,
        DevicePartState {
            requirements: Default::default(),
            assignment: Some(PartAssignment {
                selection_only: true,
                part: source.reference(),
                terminals: Default::default(),
                allow_unverified: true,
            }),
        },
        None,
    )
    .unwrap()
    .commit(&mut d)
    .unwrap();
    let after = d.session().project().clone();
    assert_eq!(
        after.devices().collect::<Vec<_>>(),
        before.devices().collect::<Vec<_>>()
    );
    assert_eq!(
        after.symbol_representations().collect::<Vec<_>>(),
        before.symbol_representations().collect::<Vec<_>>()
    );
    let report = DeviceBomReport::from_session(d.session()).unwrap();
    let row = report.rows().iter().find(|r| r.device == device).unwrap();
    assert_eq!(row.status, DevicePartStatus::Unverified);
    assert!(
        row.findings
            .iter()
            .any(|f| f.code == PartFindingCode::MappingUnknown)
    );
    assert_eq!(
        decode_project(&encode_project(&after).unwrap()).unwrap(),
        after
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
}
#[test]
fn equipment_port_mfp_is_separate_from_equipment_selection_and_survives_reload() {
    let mut p = fixture();
    let device = DeviceId::new(1).unwrap();
    let mut groups: Vec<_> = p.device(device).unwrap().connectors().cloned().collect();
    groups[0].standalone = false;
    p.set_device_connectors(device, groups).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(p, JsonFile::new(dir.path().join("p.json")));
    let r = ConnectorRef {
        device,
        connector: ConnectorId::new(1).unwrap(),
    };
    let source = part_fixture::part();
    preview_connector_part(d.session(), r, Some(source.clone()))
        .unwrap()
        .commit(&mut d)
        .unwrap();
    let after = d.session().project().clone();
    assert!(after.device_part_state(device).is_none());
    assert_eq!(after.connector(r).unwrap().part, Some(source.reference()));
    assert!(
        after
            .clone()
            .remove_manufacturer_part(source.reference())
            .is_err()
    );
    assert_eq!(
        decode_project(&encode_project(&after).unwrap()).unwrap(),
        after
    );
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project().connector(r).unwrap().part, None);
    assert_eq!(d.session().project().manufacturer_parts().len(), 0);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
}
#[test]
fn connector_library_source_and_selection_defaults_round_trip_strictly() {
    let b = body();
    let mut symbols = SymbolLibrary::default();
    symbols.publish(b.clone()).unwrap();
    let text = encode_symbol_library(&symbols).unwrap();
    assert!(text.contains("\"schema_version\": 5"));
    assert_eq!(decode_symbol_library(&text).unwrap(), symbols);
    let mut old: serde_json::Value = serde_json::from_str(&text).unwrap();
    old["schema_version"] = 4.into();
    assert!(decode_symbol_library(&old.to_string()).is_err());
    let source = part_fixture::part();
    let mut parts = ManufacturerLibrary::default();
    parts.publish(source.clone()).unwrap();
    let map = SymbolPartMapping {
        mode: MappingMode::Selection,
        symbol: b.reference(),
        part: source.reference(),
        links: Default::default(),
    };
    parts
        .mappings
        .publish(map, &b, &source, &Default::default(), true, false)
        .unwrap();
    let encoded = encode_manufacturer_library(&parts).unwrap();
    assert!(encoded.contains("\"schema_version\": 6"));
    assert_eq!(decode_manufacturer_library(&encoded).unwrap(), parts);
    let mut old: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    old["schema_version"] = 5.into();
    assert!(decode_manufacturer_library(&old.to_string()).is_err());
}
#[test]
fn reusable_connector_groups_remap_real_contacts_and_rebuild_cable_indexes() {
    let mut p = Project::new(ProjectId::new(111).unwrap());
    let root = SubsystemId::new(1).unwrap();
    p.insert_subsystem(Subsystem::new(root, "Equipment", None).unwrap())
        .unwrap();
    for d in fixture().devices() {
        p.insert_device(d.clone().in_subsystem(root)).unwrap();
    }
    p.insert_conductor(Conductor::new(
        ConductorId::new(1).unwrap(),
        Some(TerminalId::new(11).unwrap()),
        Some(TerminalId::new(21).unwrap()),
    ))
    .unwrap();
    let refs = [1, 2].map(|n| {
        Some(ConnectorRef {
            device: DeviceId::new(n).unwrap(),
            connector: ConnectorId::new(1).unwrap(),
        })
    });
    p.insert_cable(
        Cable::new(
            cable(),
            "-W1",
            CableEndpoint::Device(DeviceId::new(1).unwrap()),
            CableEndpoint::Device(DeviceId::new(2).unwrap()),
            [ConductorId::new(1).unwrap()],
        )
        .unwrap()
        .with_connectors(refs),
    )
    .unwrap();
    let source = DefinitionRef::new(
        DefinitionId::new(1).unwrap(),
        DefinitionRevisionId::new(1).unwrap(),
    );
    let revision = Arc::new(SubsystemRevision::new(source, root, p).unwrap());
    let mut library = SubsystemLibrary::default();
    library.publish(revision.clone()).unwrap();
    let text = encode_library(&library).unwrap();
    assert!(text.contains("\"schema_version\": 9"));
    assert_eq!(decode_library(&text).unwrap(), library);
    let ids = InstanceIds {
        subsystems: [(root, SubsystemId::new(100).unwrap())].into(),
        devices: [1, 2]
            .map(|n| (DeviceId::new(n).unwrap(), DeviceId::new(n + 100).unwrap()))
            .into(),
        terminals: [11, 12, 21, 22]
            .map(|n| {
                (
                    TerminalId::new(n).unwrap(),
                    TerminalId::new(n + 100).unwrap(),
                )
            })
            .into(),
        conductors: [(ConductorId::new(1).unwrap(), ConductorId::new(101).unwrap())].into(),
        cables: [(cable(), CableId::new(201).unwrap())].into(),
        ..Default::default()
    };
    let plan = revision
        .materialize(ids, None, "Equipment copy", Default::default())
        .unwrap();
    assert_eq!(
        plan.devices[0]
            .connector(ConnectorId::new(1).unwrap())
            .unwrap()
            .contacts
            .keys()
            .copied()
            .collect::<Vec<_>>(),
        [TerminalId::new(111).unwrap(), TerminalId::new(112).unwrap()]
    );
    assert_eq!(
        plan.cables[0].connector(End::A).unwrap().device,
        DeviceId::new(101).unwrap()
    );
}
