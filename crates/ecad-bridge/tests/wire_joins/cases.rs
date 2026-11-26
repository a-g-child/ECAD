//! Route targets are explicit electrical joins, not accidental connectivity from hover/snap.
use super::*;
fn draft(
    b: &mut DesktopBridge,
    session: &str,
    origin: Value,
    cursor: [&str; 2],
    join: Value,
    snap: bool,
) -> Value {
    call(b,json!({"type":"wire","request":{"operation":"preview","session":session,"placement":{"origin":origin,"source":null,"destination":null,"join":join,"points":[],"vertical_first":false,"choice":null,"cursor":{"x":cursor[0],"y":cursor[1],"exact":!snap,"suppressed":!snap,"candidate":null,"tolerance_um":1000}}}})).unwrap()["wire"].clone()
}
fn create(b: &mut DesktopBridge, from: [&str; 2], to: [&str; 2]) -> Value {
    let session = begin(b);
    let p = draft(b, &session, json!(from), to, Value::Null, false);
    commit(b, p["token"].clone()).unwrap()["select"][0].clone()
}
fn resume(b: &mut DesktopBridge, route: &Value) -> String {
    let c = ctx(b, json!([route]));
    call(b,json!({"type":"wire","request":{"operation":"continue","context":c,"route":route["id"],"end":"B","start":["100000","80000"],"tolerance_um":0}})).unwrap()["wire"]["session"].as_str().unwrap().into()
}
fn rows(s: &Value, kind: &str) -> usize {
    s["objects"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["target"]["kind"] == kind)
        .count()
}
#[test]
fn blocked_branches_name_the_target_and_offer_other_connection_points() {
    for (origin, cursor, target) in [
        (["35000", "30000"], ["35000", "15000"], "cable"),
        (["85000", "-30000"], ["85000", "-15000"], "wire"),
    ] {
        let mut b = DesktopBridge::demo().unwrap();
        let before = snap(&b);
        let session = begin(&mut b);
        let hover = draft(&mut b, &session, json!(origin), cursor, Value::Null, true);
        assert_eq!(hover["connector"]["kind"], "section");
        assert_eq!(hover["connector"]["available"], false);
        assert_eq!(
            hover["connector"]["label"],
            format!(
                "Can’t join to the middle of this {target}. Choose a free end, device pin or junction."
            )
        );
        assert_eq!(hover["message"], hover["connector"]["label"]);
        assert_eq!(hover["valid"], false);
        assert!(commit(&mut b, hover["token"].clone()).is_err());
        let after = snap(&b);
        for field in ["revision", "scene", "objects"] {
            assert_eq!(after[field], before[field], "{field}");
        }
    }
}

#[test]
fn hover_cannot_join_click_captures_a_branch_and_history_and_reopen_preserve_actual_junction() {
    let mut b = setup();
    let target = create(&mut b, ["110000", "60000"], ["150000", "60000"]);
    let source = create(&mut b, ["90000", "80000"], ["100000", "80000"]);
    let before = snap(&b);
    let session = resume(&mut b, &source);
    let hover = draft(
        &mut b,
        &session,
        Value::Null,
        ["130000", "60500"],
        Value::Null,
        true,
    );
    assert_eq!(hover["connector"]["kind"], "section");
    assert_eq!(hover["connector"]["target"], target);
    assert_eq!(hover["connector"]["position"], json!(["130000", "60000"]));
    assert_eq!(hover["connector"]["available"], true);
    assert_eq!(hover["valid"], false);
    assert!(commit(&mut b, hover["token"].clone()).is_err());
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let capture = json!({"kind":"section","route":target["id"],"segment":hover["connector"]["segment"],"position":hover["connector"]["position"]});
    let accepted = draft(
        &mut b,
        &session,
        Value::Null,
        ["130000", "60000"],
        capture,
        false,
    );
    assert_eq!(accepted["valid"], true);
    assert!(!accepted["join_notices"].as_array().unwrap().is_empty());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    commit(&mut b, accepted["token"].clone()).unwrap();
    let after = snap(&b);
    assert_eq!(rows(&after, "conductor"), rows(&before, "conductor") + 1);
    assert_eq!(rows(&after, "device"), rows(&before, "device") + 1);
    assert_eq!(
        after["scene"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["shape"] == "junction")
            .count(),
        1
    );
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    assert_eq!(snap(&b)["objects"], before["objects"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("branch.json");
    b.save_as(&file).unwrap();
    b.open(&file).unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
}
#[test]
fn explicit_end_join_merges_existing_wires_without_a_dot_and_consumes_only_the_latest_proposal() {
    let mut b = setup();
    let target = create(&mut b, ["110000", "60000"], ["150000", "60000"]);
    let source = create(&mut b, ["90000", "80000"], ["100000", "80000"]);
    let before = snap(&b);
    let session = resume(&mut b, &source);
    let hover = draft(
        &mut b,
        &session,
        Value::Null,
        ["110000", "60000"],
        Value::Null,
        true,
    );
    assert_eq!(hover["connector"]["kind"], "free_end");
    assert_eq!(hover["connector"]["end"], "A");
    assert_eq!(hover["valid"], false);
    let capture =
        json!({"kind":"free_end","route":target["id"],"end":"A","position":["110000","60000"]});
    let accepted = draft(
        &mut b,
        &session,
        Value::Null,
        ["110000", "60000"],
        capture.clone(),
        false,
    );
    assert_eq!(accepted["valid"], true);
    assert_eq!(accepted["removed"], json!([target]));
    let away = draft(
        &mut b,
        &session,
        Value::Null,
        ["100000", "90000"],
        Value::Null,
        false,
    );
    assert!(commit(&mut b, accepted["token"].clone()).is_err());
    assert_eq!(snap(&b)["revision"], before["revision"]);
    assert_eq!(away["valid"], true);
    let accepted = draft(
        &mut b,
        &session,
        Value::Null,
        ["110000", "60000"],
        capture,
        false,
    );
    let selected = commit(&mut b, accepted["token"].clone()).unwrap();
    assert_eq!(selected["select"][0], source);
    let after = snap(&b);
    assert_eq!(rows(&after, "conductor"), rows(&before, "conductor") - 1);
    assert_eq!(rows(&after, "device"), rows(&before, "device"));
    assert!(
        !after["scene"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["target"] == target)
    );
    assert!(
        !after["scene"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["shape"] == "junction")
    );
    assert!(commit(&mut b, accepted["token"].clone()).is_err());
    action(&mut b, "document.undo").unwrap();
    assert_eq!(snap(&b)["scene"], before["scene"]);
    action(&mut b, "document.redo").unwrap();
    assert_eq!(snap(&b)["scene"], after["scene"]);
}

#[test]
fn a_captured_join_beats_a_later_hover_over_an_unrelated_real_pin() {
    let mut b = setup();
    let target = create(&mut b, ["110000", "60000"], ["150000", "60000"]);
    let source = create(&mut b, ["90000", "80000"], ["100000", "80000"]);
    let before = snap(&b);
    let session = resume(&mut b, &source);
    let capture =
        json!({"kind":"free_end","route":target["id"],"end":"A","position":["110000","60000"]});
    // The stale hover lies exactly on the real -WIRE-B terminal; the accepted end stays authoritative.
    let accepted = draft(
        &mut b,
        &session,
        Value::Null,
        ["85000", "45000"],
        capture,
        true,
    );
    assert_eq!(accepted["connector"]["target"], target);
    assert_eq!(accepted["connector"]["kind"], "free_end");
    assert_eq!(accepted["cursor"], json!(["110000", "60000"]));
    assert_eq!(accepted["valid"], true);
    commit(&mut b, accepted["token"].clone()).unwrap();
    let after = snap(&b);
    assert_eq!(rows(&after, "conductor"), rows(&before, "conductor") - 1);
    let route = after["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"] == source)
        .unwrap();
    assert_eq!(route["route_free_ends"], json!([true, true]));
}
