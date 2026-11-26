//! Strict offline cable declarations, exact values and catalogue identity boundaries.
use ecad_adapters::*;
use ecad_app::*;
use ecad_domain::*;
use serde_json::{Value, json};
use std::sync::Arc;
#[path = "support/cable_part_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn strict_v30_roundtrip_preserves_old_bytes_and_rejects_malformed_data() {
    let old = encode_project(&project()).unwrap();
    assert_eq!(encode_project(&decode_project(&old).unwrap()).unwrap(), old);
    let text = encode_project(&selected()).unwrap();
    let raw: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(raw["schema_version"], 30);
    assert_eq!(
        encode_project(&decode_project(&text).unwrap()).unwrap(),
        text
    );
    for version in [1, 13, 26, 29, 32] {
        let mut v = raw.clone();
        v["schema_version"] = json!(version);
        assert!(decode_project(&v.to_string()).is_err());
    }
    for edit in 0..9 {
        let mut v = raw.clone();
        let p = &mut v["cable_parts"];
        match edit {
            0 => *p = Value::Null,
            1 => p["extra"] = json!(true),
            2 => {
                let a = p["sources"][0].clone();
                p["sources"].as_array_mut().unwrap().push(a);
            }
            3 => p["sources"][0]["cores"][0]["nominal_area_um2"] = json!(750000),
            4 => p["sources"][0]["cores"][0]["max_current_ma"] = json!("0"),
            5 => {
                let a = p["cables"][0].clone();
                p["cables"].as_array_mut().unwrap().push(a);
            }
            6 => {
                p["cables"][0]["assignment"]["cores"][0]["conductor"] =
                    json!("00000000000000000000000000000004")
            }
            7 => p["sources"][0]["cores"][0]["roles"] = json!(["signal", "signal"]),
            _ => p["sources"][0]["construction"]["screens"][0]
                .as_array_mut()
                .unwrap()
                .push(json!(core(101).to_string())),
        }
        assert!(
            decode_project(&v.to_string()).is_err(),
            "accepted malformed edit {edit}"
        );
    }
    let mut v: Value = serde_json::from_str(&old).unwrap();
    v["cable_parts"] = json!(null);
    assert!(decode_project(&v.to_string()).is_err());
}
#[test]
fn immutable_sources_validate_local_cores_and_share_reference_namespace_with_device_parts() {
    #[allow(dead_code)]
    #[path = "support/manufacturer_part_fixture.rs"]
    mod devices;
    for edit in 0..5 {
        let mut c = part().content().clone();
        match edit {
            0 => c.cores[0].roles.clear(),
            1 => c.cores[0].id = c.cores[1].id,
            2 => c.cores[0].max_current_ma = Some(0),
            3 => c
                .construction
                .as_mut()
                .unwrap()
                .pairs
                .push([core(101), core(103)]),
            _ => c
                .construction
                .as_mut()
                .unwrap()
                .screens
                .push([core(999)].into()),
        }
        assert!(CablePart::new(c).is_err());
    }
    let mut p = selected();
    assert!(!p.insert_cable_part(part()).unwrap());
    let original = p.clone();
    let mut conflict = part().content().clone();
    conflict.description = "Changed immutable body".into();
    assert!(
        p.insert_cable_part(Arc::new(CablePart::new(conflict).unwrap()))
            .is_err()
    );
    assert_eq!(p, original);
    let mut device = devices::part().content().clone();
    device.reference = reference();
    let device = Arc::new(ManufacturerPart::new(device).unwrap());
    assert!(p.insert_manufacturer_part(device.clone()).is_err());
    assert_eq!(p, original);
    let mut reverse = project();
    reverse.insert_manufacturer_part(device).unwrap();
    let before = reverse.clone();
    assert!(reverse.insert_cable_part(part()).is_err());
    assert_eq!(reverse, before);
}
#[test]
fn exact_integer_limits_and_missing_area_role_and_rating_declarations_remain_explicit() {
    let mut p = project();
    let mut c = part().content().clone();
    for core in &mut c.cores {
        core.max_voltage_mv = Some(u64::MAX);
        core.nominal_area = Some(NominalArea::new(u64::MAX).unwrap());
    }
    for n in 1..=3 {
        let mut a = p.conductor(wire(n)).unwrap().physical().clone();
        a.nominal_area = Some(NominalArea::new(u64::MAX).unwrap());
        p.set_conductor_physical(wire(n), a).unwrap();
    }
    let mut s = state();
    for r in s.requirements.values_mut() {
        r.voltage_mv = Some(u64::MAX);
        r.current_ma = Some(0);
    }
    p.insert_cable_part(Arc::new(CablePart::new(c).unwrap()))
        .unwrap();
    p.set_cable_part_state(cable(1), s).unwrap();
    let text = encode_project(&p).unwrap();
    assert!(text.contains("18446744073709551615"));
    assert_eq!(decode_project(&text).unwrap(), p);
    let mut p = project();
    for n in 1..=3 {
        let mut a = p.conductor(wire(n)).unwrap().physical().clone();
        a.nominal_area = None;
        p.set_conductor_physical(wire(n), a).unwrap();
    }
    p.insert_cable_part(part()).unwrap();
    let mut s = state();
    s.requirements.clear();
    let f = p.cable_part_findings(cable(1), &s).unwrap();
    assert_eq!(f.len(), 12);
    assert!(
        f.iter()
            .any(|f| f.code == CablePartFindingCode::AreaRequirementUnknown)
    );
    assert!(p.set_cable_part_state(cable(1), s.clone()).is_err());
    s.assignment.as_mut().unwrap().allow_unverified = true;
    p.set_cable_part_state(cable(1), s).unwrap();
    assert_eq!(
        CableBomReport::from_session(&Session::new(p))
            .unwrap()
            .rows()[0]
            .status,
        CablePartStatus::Unverified
    );
}
