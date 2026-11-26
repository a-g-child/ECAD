//! Generic cable catalogue invariants and durable storage regressions.
use ecad_domain::*;
use std::sync::Arc;
fn body(revision: u128, cores: u16) -> CableRevision {
    CableRevision::new(
        CableRef {
            definition: CableDefinitionId::new(1).unwrap(),
            revision: CableRevisionId::new(revision).unwrap(),
        },
        CableSpecification {
            name: "Signal cable".into(),
            cores,
            layers: vec![],
            core_layout: Default::default(),
            manufacturer: String::new(),
            part_number: String::new(),
            reference: String::new(),
            attributes: Default::default(),
            groups: vec![],
            properties: vec![],
            photos: vec![],
        },
    )
    .unwrap()
}
#[test]
fn cable_types_retain_exact_revisions_and_independent_catalogue_organisation() {
    let mut c = CableLibrary::default();
    let first = body(2, 4);
    let second = body(3, 8);
    c.publish(Arc::new(first.clone())).unwrap();
    c.publish(Arc::new(second.clone())).unwrap();
    assert_eq!(c.revision_number(first.reference()), Some(1));
    assert_eq!(c.revision_number(second.reference()), Some(2));
    c.set_recommended(first.reference().definition, Some(second.reference()))
        .unwrap();
    let id = CableCategoryId::new(1).unwrap();
    c.set_category(CableCategory {
        id,
        parent: None,
        name: "Data / signal".into(),
    })
    .unwrap();
    c.set_metadata(
        first.reference().definition,
        CableMetadata {
            category: Some(id),
            description: "Ethernet".into(),
            tags: vec!["CAT6".into()],
            removed: true,
        },
    )
    .unwrap();
    assert_eq!(c.revision(first.reference()), Some(&first));
    assert_eq!(c.revision(second.reference()), Some(&second));
    assert!(c.remove_category(id).is_err());
    assert!(c.publish(Arc::new(body(2, 12))).is_err());
    assert_eq!(c.revision(first.reference()), Some(&first));
}
#[test]
fn categories_reject_cycles_sibling_conflicts_and_nonempty_removal_atomically() {
    let mut c = CableLibrary::default();
    let a = CableCategoryId::new(1).unwrap();
    let b = CableCategoryId::new(2).unwrap();
    c.set_category(CableCategory {
        id: a,
        parent: None,
        name: "Power".into(),
    })
    .unwrap();
    c.set_category(CableCategory {
        id: b,
        parent: Some(a),
        name: "Flexible".into(),
    })
    .unwrap();
    let before = c.clone();
    assert!(
        c.set_category(CableCategory {
            id: a,
            parent: Some(b),
            name: "Power".into()
        })
        .is_err()
    );
    assert_eq!(c, before);
    assert!(
        c.set_category(CableCategory {
            id: CableCategoryId::new(3).unwrap(),
            parent: None,
            name: " power ".into()
        })
        .is_err()
    );
    assert!(c.remove_category(a).is_err());
    assert_eq!(c, before);
    c.set_category(CableCategory {
        id: b,
        parent: None,
        name: "Flexible".into(),
    })
    .unwrap();
    c.remove_category(a).unwrap();
}
#[test]
fn invalid_counts_named_properties_and_duplicate_tags_do_not_publish() {
    for cores in [0, 129] {
        let b = body(2, 4);
        let mut s = b.specification().clone();
        s.cores = cores;
        assert!(CableRevision::new(b.reference(), s).is_err());
    }
    let b = body(2, 4);
    let mut s = b.specification().clone();
    s.properties = vec![
        CableProperty {
            label: "Outer diameter (mm)".into(),
            value: "8.1".into(),
        },
        CableProperty {
            label: " outer DIAMETER (mm) ".into(),
            value: "10".into(),
        },
    ];
    assert!(CableRevision::new(b.reference(), s).is_err());
    let mut c = CableLibrary::default();
    c.publish(Arc::new(b.clone())).unwrap();
    let before = c.clone();
    assert!(
        c.set_metadata(
            b.reference().definition,
            CableMetadata {
                tags: vec!["Power".into(), " power ".into()],
                ..Default::default()
            }
        )
        .is_err()
    );
    assert_eq!(c, before);
}

#[test]
fn mechanical_and_signal_values_preserve_precision_and_require_measurement_conditions() {
    let cable = body(3, 2);
    let check = |fields: &[(&str, &str)]| {
        let mut spec = cable.specification().clone();
        spec.attributes = fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        CableRevision::new(cable.reference(), spec)
    };
    for key in [
        "outer_diameter_mm",
        "installation_bend_radius_mm",
        "flex_bend_radius_mm",
        "impedance_ohm",
    ] {
        assert_eq!(
            check(&[(key, "6.90")]).unwrap().specification().attributes[key],
            "6.90"
        );
        for invalid in ["0.00", "-1", "NaN", "1e2", "1 mm", "1.2.3"] {
            assert!(check(&[(key, invalid)]).is_err());
        }
    }
    let loss = "attenuation_db_per_100m";
    let freq = "attenuation_frequency_mhz";
    assert!(check(&[(loss, "0"), (freq, "1500")]).is_ok());
    for fields in [
        vec![(loss, "1")],
        vec![(freq, "100")],
        vec![(loss, "-1"), (freq, "1")],
        vec![(loss, "1"), (freq, "0")],
    ] {
        assert!(check(&fields).is_err());
    }
}
