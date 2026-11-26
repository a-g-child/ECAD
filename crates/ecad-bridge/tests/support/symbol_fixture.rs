//! Existing manipulation regressions explicitly build a valid fixture after blank New.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::json;
pub fn seed(b: &mut DesktopBridge) {
    for edit in [
        json!({"kind":"primitive","primitive":"rectangle","start":["0","0"],"end":["20000","10000"]}),
        json!({"kind":"primitive","primitive":"line","start":["-5000","5000"],"end":["0","5000"]}),
        json!({"kind":"primitive","primitive":"line","start":["20000","5000"],"end":["25000","5000"]}),
        json!({"kind":"add_pin","label":"1","position":["-5000","5000"]}),
        json!({"kind":"add_pin","label":"2","position":["25000","5000"]}),
        json!({"kind":"properties","name":"Generic two-pin device"}),
    ] {
        let s = serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone();
        let request = json!({"type":"symbol_edit","input":s["next_input"],"context":{"revision":s["revision"],"editor":s["symbol_editor"]["revision"],"selection":[],"focus":"canvas"},"edit":edit});
        b.handle(serde_json::from_value::<Request>(request).unwrap())
            .unwrap();
    }
}
