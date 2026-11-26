//! Host layout requests are nonmutating and obey the owning editor's input guards.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};

fn snapshot(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snapshot(b);
    let editor = if !s["symbol_editor"].is_null() {
        s["symbol_editor"]["revision"].clone()
    } else {
        s["template_editor"]["revision"].clone()
    };
    json!({"revision":s["revision"],"editor":editor,"selection":[],"view":null,"sheet":null,"focus":"workspace"})
}
fn action(b: &mut DesktopBridge, id: &str) -> Value {
    let request =
        json!({"type":"action","action":id,"context":context(b),"input":snapshot(b)["next_input"]});
    serde_json::to_value(
        b.handle(serde_json::from_value::<Request>(request).unwrap())
            .unwrap(),
    )
    .unwrap()
}
fn check(b: &mut DesktopBridge) {
    let before = snapshot(b);
    for (id, expected) in [
        ("workspace.appearance", "appearance_settings"),
        ("workspace.layout.ribbon", "layout_toggle_ribbon"),
        ("workspace.layout.drafting", "layout_drafting"),
        ("workspace.layout.inspecting", "layout_inspecting"),
        ("workspace.layout.reset", "layout_reset"),
    ] {
        assert_eq!(action(b, id)["request"], expected);
        let after = snapshot(b);
        for field in [
            "revision",
            "dirty",
            "scene",
            "template_editor",
            "symbol_editor",
        ] {
            assert_eq!(after[field], before[field], "{id}: {field}");
        }
    }
}
#[test]
fn layout_requests_preserve_drawing_template_and_symbol_state() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(dir.path().join("templates.json"))
        .unwrap();
    check(&mut b);
    action(&mut b, "library.templates");
    assert!(!snapshot(&b)["template_editor"].is_null());
    check(&mut b);
    action(&mut b, "template.close");
    action(&mut b, "symbol.new");
    assert!(!snapshot(&b)["symbol_editor"].is_null());
    check(&mut b);
}
