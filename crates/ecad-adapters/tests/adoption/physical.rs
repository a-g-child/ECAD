//! Physical bodies publish immutably, materialize independently and adopt only by explicit revision.
use super::support::*;
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use std::sync::Arc;

fn physical_revision(n: u128) -> Arc<SubsystemRevision> {
    let mut body = decode_project(include_str!("../fixtures/sensor-module-v3.json")).unwrap();
    body.set_conductor_physical(
        ConductorId::new(2).unwrap(),
        ConductorPhysical {
            core_mark: Some(CoreMark::new("01".into()).unwrap()),
            colours: Some(PhysicalColours::new(vec!["black".into()]).unwrap()),
            nominal_area: Some(NominalArea::parse_mm2("0.75").unwrap()),
        },
    )
    .unwrap();
    Arc::new(SubsystemRevision::new(source(n), SubsystemId::new(10).unwrap(), body).unwrap())
}

#[test]
fn physical_adoption_is_reviewed_and_pinned_properties_require_make_local_with_exact_undo() {
    let target = physical_revision(2);
    let (mut s, a, b) = setup(Arc::clone(&target));
    let wire = a.ids().conductors[&ConductorId::new(2).unwrap()];
    let other = b.ids().conductors[&ConductorId::new(2).unwrap()];
    let before = s.project().clone();
    for (property, value) in [
        (
            PropertyId::NominalArea,
            PropertyValue::OptionalArea(Some(NominalArea::parse_mm2("0.75").unwrap())),
        ),
        (
            PropertyId::CoreMark,
            PropertyValue::OptionalText(Some("01".into())),
        ),
        (
            PropertyId::PhysicalColours,
            PropertyValue::PhysicalColours(Some(
                PhysicalColours::new(vec!["black".into()]).unwrap(),
            )),
        ),
    ] {
        assert!(matches!(
            s.project()
                .property(ObjectRef::Conductor(wire), property)
                .unwrap()
                .access,
            PropertyAccess::ReadOnly(PropertyRestriction::PinnedInstance(_))
        ));
        assert!(
            s.execute(
                s.revision(),
                Command::SetProperty {
                    target: ObjectRef::Conductor(wire),
                    property,
                    value
                }
            )
            .is_err()
        );
    }
    assert_eq!(s.project(), &before);
    let preview = plan(&s, &a).unwrap();
    assert!(
        preview
            .changes
            .conductors
            .modified
            .contains(&ConductorId::new(2).unwrap())
    );
    s.execute(s.revision(), preview.command).unwrap();
    assert_eq!(
        s.project().conductor(wire).unwrap().physical(),
        target
            .content()
            .conductor(ConductorId::new(2).unwrap())
            .unwrap()
            .physical()
    );
    assert!(s.project().conductor(other).unwrap().physical().is_empty());
    assert_eq!(
        decode_project(&encode_project(s.project()).unwrap()).unwrap(),
        *s.project()
    );
    let pinned = s.project().clone();
    s.execute_batch(
        s.revision(),
        vec![
            Command::DetachInstance(a.root()),
            Command::SetProperty {
                target: ObjectRef::Conductor(wire),
                property: PropertyId::NominalArea,
                value: PropertyValue::OptionalArea(None),
            },
        ],
    )
    .unwrap();
    assert!(s.project().local_origin(a.root()).is_some());
    assert_eq!(
        s.project().conductor(wire).unwrap().physical().nominal_area,
        None
    );
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &pinned);
    s.undo(s.revision()).unwrap();
    assert_eq!(s.project(), &before);
}

#[test]
fn physical_source_bodies_roundtrip_library_v2_and_never_rewrite_published_v1_bodies() {
    let dir = tempfile::tempdir().unwrap();
    let file = LibraryFile::new(dir.path().join("physical-library.json"));
    let mut publisher = LibraryPublisher::new(file.clone());
    publisher
        .publish(revision(1, |_| {}), Recommendation::RecommendPublished)
        .unwrap();
    let old: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(file.path()).unwrap()).unwrap();
    assert_eq!(old["schema_version"], 1);
    let body = physical_revision(2);
    publisher
        .publish(Arc::clone(&body), Recommendation::RecommendPublished)
        .unwrap();
    let encoded = std::fs::read_to_string(file.path()).unwrap();
    let current: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(current["schema_version"], 2);
    assert_eq!(current["revisions"][0], old["revisions"][0]);
    assert_eq!(current["revisions"][1]["body"]["schema_version"], 4);
    let loaded = LibraryPublisher::open(file.clone()).unwrap();
    assert_eq!(loaded.catalog().revision(source(2)), Some(body.as_ref()));
    let mut downgraded = current.clone();
    downgraded["schema_version"] = 1.into();
    assert!(decode_library(&downgraded.to_string()).is_err());
    let mut downgraded_body = current.clone();
    downgraded_body["revisions"][1]["body"]["schema_version"] = 3.into();
    assert!(decode_library(&downgraded_body.to_string()).is_err());
    assert!(
        publisher
            .publish(physical_revision(1), Recommendation::KeepCurrent)
            .is_err()
    );
    assert_eq!(std::fs::read_to_string(file.path()).unwrap(), encoded);
    // Physical values copy to fresh occurrence identities, with cable-local marks independent.
    let mut p = Project::new(ProjectId::new(707).unwrap());
    p.insert_definition(body).unwrap();
    let mut s = Session::new(p);
    for name in ["Left", "Right"] {
        let revision = s.project().definition(source(2)).unwrap();
        let ids = RandomIds::instance_ids(revision, InstanceLimits::default()).unwrap();
        let wire = ids.conductors[&ConductorId::new(2).unwrap()];
        let commands = instance_commands(
            s.project(),
            source(2),
            ids,
            None,
            name,
            InstanceLimits::default(),
        )
        .unwrap();
        s.execute_batch(s.revision(), commands).unwrap();
        assert_eq!(s.project().wire_number(wire), None);
        assert_eq!(
            s.project()
                .conductor(wire)
                .unwrap()
                .physical()
                .core_mark
                .as_ref()
                .unwrap()
                .as_str(),
            "01"
        );
    }
    s.project().validate().unwrap();
    let text = encode_project(s.project()).unwrap();
    assert_eq!(decode_project(&text).unwrap(), *s.project());
    let mut tampered: serde_json::Value = serde_json::from_str(&text).unwrap();
    let conductor = tampered["conductors"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c.get("physical").is_some())
        .unwrap();
    conductor["physical"]["core_mark"] = "Different".into();
    assert!(decode_project(&tampered.to_string()).is_err());
}
