//! Real connector contacts across collapsed and detailed views, with exact history and storage.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::{collections::BTreeSet, sync::Arc};
#[path = "connectors/fixtures.rs"]
mod fixtures;
#[path = "symbols/support.rs"]
#[allow(dead_code)]
mod support;
use fixtures::*;
#[path = "connectors/mfp_and_reuse.rs"]
mod mfp_and_reuse;
#[path = "support/manufacturer_part_fixture.rs"]
#[allow(dead_code)]
mod part_fixture;
#[path = "connectors/path_editing.rs"]
mod path_editing;
#[test]
fn automatic_cable_uses_local_references_and_detailed_views_share_real_contacts() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let before = d.session().project().clone();
    create(&mut d, true);
    let after = d.session().project().clone();
    assert_eq!(after.devices().len(), 2);
    assert_eq!(after.conductors().len(), 2);
    assert_eq!(after.symbol_cable_links().len(), 1);
    for w in after.conductors() {
        let n = w.physical().core_mark.as_ref().unwrap().as_str();
        assert_eq!(
            after
                .device(DeviceId::new(1).unwrap())
                .unwrap()
                .terminals()
                .find(|t| t.number() == n)
                .unwrap()
                .id(),
            w.endpoint(End::A).unwrap()
        );
        assert_eq!(
            after
                .device(DeviceId::new(2).unwrap())
                .unwrap()
                .terminals()
                .find(|t| t.number() == n)
                .unwrap()
                .id(),
            w.endpoint(End::B).unwrap()
        );
    }
    assert_eq!(
        ConnectionReport::from_session(d.session()).devices().len(),
        2
    );
    let encoded = encode_project(&after).unwrap();
    assert_eq!(decode_project(&encoded).unwrap(), after);
    let mut downgraded: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(downgraded["schema_version"], 37);
    downgraded["schema_version"] = 36.into();
    assert!(decode_project(&downgraded.to_string()).is_err());
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    d.redo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &after);
    // Another overview uses the same actual cable and retains actual A/B despite reversed selection.
    for n in [1, 2] {
        let mut s = after.symbol_representation(sid(n)).unwrap().clone();
        s.id = sid(n + 20);
        s.view = view(2);
        d.execute(
            d.session().revision(),
            SymbolCommand::InsertRepresentation(Box::new(s)).into(),
        )
        .unwrap();
    }
    preview_connector_cable(
        d.session(),
        view(2),
        [sid(22), sid(21)],
        CableId::new(999).unwrap(),
        "ignored".into(),
        vec![],
        true,
    )
    .unwrap()
    .commit(&mut d)
    .unwrap();
    let p = d.session().project();
    assert_eq!(p.cables().len(), 1);
    assert_eq!(p.conductors().len(), 2);
    assert_eq!(p.symbol_cable_links().len(), 2);
    assert_eq!(p.symbol_cable_link(view(2), cable()).unwrap().a, sid(21));
    assert_eq!(decode_project(&encode_project(p).unwrap()).unwrap(), *p);
}
#[test]
fn custom_cable_leaves_ends_unresolved_and_unused_is_an_explicit_validated_state() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    create(&mut d, false);
    assert!(
        d.session()
            .project()
            .conductors()
            .all(|w| w.endpoint(End::A).is_none() && w.endpoint(End::B).is_none())
    );
    let r = ConnectorRef {
        device: DeviceId::new(1).unwrap(),
        connector: ConnectorId::new(1).unwrap(),
    };
    let t = TerminalId::new(11).unwrap();
    preview_connector_unused(d.session(), view(1), r, BTreeSet::from([t]))
        .unwrap()
        .commit(&mut d)
        .unwrap();
    let unchanged = d.session().project().clone();
    assert!(
        d.execute(
            d.session().revision(),
            Command::SetTermination {
                conductor: ConductorId::new(1).unwrap(),
                end: End::A,
                terminal: Some(t)
            }
        )
        .is_err()
    );
    assert_eq!(d.session().project(), &unchanged);
    preview_connector_unused(d.session(), view(1), r, BTreeSet::new())
        .unwrap()
        .commit(&mut d)
        .unwrap();
    d.execute(
        d.session().revision(),
        Command::SetTermination {
            conductor: ConductorId::new(1).unwrap(),
            end: End::A,
            terminal: Some(t),
        },
    )
    .unwrap();
    assert!(preview_connector_unused(d.session(), view(1), r, BTreeSet::from([t])).is_err());
}
#[test]
fn removing_overview_keeps_cable_and_undo_restores_exact_depictions() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    create(&mut d, true);
    let before = d.session().project().clone();
    let commands = drawing_delete_plan(
        &before,
        view(1),
        &BTreeSet::from([ObjectRef::Symbol(sid(1))]),
    )
    .unwrap();
    d.execute_batch(d.session().revision(), commands).unwrap();
    assert_eq!(d.session().project().cables().len(), 1);
    assert_eq!(d.session().project().symbol_cable_links().len(), 0);
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
    let commands = electrical_delete_plan(
        &before,
        view(1),
        &BTreeSet::from([ObjectRef::Cable(cable())]),
    )
    .unwrap();
    d.execute_batch(d.session().revision(), commands).unwrap();
    assert_eq!(d.session().project().cables().len(), 0);
    d.undo(d.session().revision()).unwrap();
    assert_eq!(d.session().project(), &before);
}
#[test]
fn equipment_ports_group_existing_pins_and_reject_overlaps() {
    let p = support::project();
    let mut session = Session::new(p);
    session
        .execute_batch(session.revision(), support::place(1, 0))
        .unwrap();
    let p = session.project().clone();
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(p, JsonFile::new(dir.path().join("p.json")));
    preview_connector_group(
        d.session(),
        sid(1),
        ConnectorId::new(2).unwrap(),
        "ETH1".into(),
    )
    .unwrap()
    .commit(&mut d)
    .unwrap();
    assert_eq!(d.session().project().devices().len(), 1);
    assert!(
        preview_connector_group(
            d.session(),
            sid(1),
            ConnectorId::new(3).unwrap(),
            "ETH2".into()
        )
        .is_err()
    );
    assert_eq!(
        decode_project(&encode_project(d.session().project()).unwrap()).unwrap(),
        *d.session().project()
    );
}
#[test]
fn automatic_matching_keeps_leading_zeroes_distinct_and_never_uses_terminal_order() {
    let mut p = fixture();
    let device = DeviceId::new(2).unwrap();
    let mut groups: Vec<_> = p.device(device).unwrap().connectors().cloned().collect();
    *groups[0]
        .contacts
        .get_mut(&TerminalId::new(22).unwrap())
        .unwrap() = "01".into();
    p.set_device_connectors(device, groups).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(p, JsonFile::new(dir.path().join("p.json")));
    preview_connector_cable(
        d.session(),
        view(1),
        [sid(1), sid(2)],
        cable(),
        "-W1".into(),
        [1, 2, 3].map(|n| ConductorId::new(n).unwrap()).into(),
        true,
    )
    .unwrap()
    .commit(&mut d)
    .unwrap();
    let p = d.session().project();
    let one = p
        .conductors()
        .find(|c| c.physical().core_mark.as_ref().unwrap().as_str() == "1")
        .unwrap();
    let padded = p
        .conductors()
        .find(|c| c.physical().core_mark.as_ref().unwrap().as_str() == "01")
        .unwrap();
    assert_eq!(one.endpoint(End::A), Some(TerminalId::new(11).unwrap()));
    assert_eq!(one.endpoint(End::B), None);
    assert_eq!(padded.endpoint(End::A), None);
    assert_eq!(padded.endpoint(End::B), Some(TerminalId::new(22).unwrap()));
}
#[test]
fn connector_previews_reject_stale_revisions_and_label_edits_keep_their_groups() {
    let dir = tempfile::tempdir().unwrap();
    let mut d = Document::new(fixture(), JsonFile::new(dir.path().join("p.json")));
    let r = ConnectorRef {
        device: DeviceId::new(1).unwrap(),
        connector: ConnectorId::new(1).unwrap(),
    };
    let preview = preview_connector_unused(
        d.session(),
        view(1),
        r,
        BTreeSet::from([TerminalId::new(11).unwrap()]),
    )
    .unwrap();
    let before = d.session().project().connector(r).unwrap().clone();
    d.execute(
        d.session().revision(),
        Command::SetProperty {
            target: ObjectRef::Device(r.device),
            property: PropertyId::Designation,
            value: PropertyValue::Text("-RENAMED".into()),
        },
    )
    .unwrap();
    assert_eq!(d.session().project().connector(r), Some(&before));
    let current = d.session().project().clone();
    assert!(preview.commit(&mut d).is_err());
    assert_eq!(d.session().project(), &current);
}

#[path = "connectors/editing_parity.rs"]
mod editing_parity;

#[path = "connectors/overview.rs"]
mod overview;

#[path = "connectors/clipboard.rs"]
mod clipboard;
