//! Text parity, exact persistence/history and shared primitive geometry through real commands.
use ecad_bridge::{DesktopBridge, Request};
use serde_json::{Value, json};
fn snap(b: &DesktopBridge) -> Value {
    serde_json::to_value(b.snapshot()).unwrap()["snapshot"].clone()
}
fn context(b: &DesktopBridge) -> Value {
    let s = snap(b);
    json!({"revision":s["revision"],"editor":s["template_editor"]["revision"],"selection":[],"view":s["views"][0]["id"],"sheet":s["sheets"][0]["id"],"focus":"canvas"})
}
fn call(b: &mut DesktopBridge, value: Value) -> Result<Value, ecad_bridge::BridgeError> {
    b.handle(serde_json::from_value::<Request>(value).unwrap())
        .map(|r| serde_json::to_value(r).unwrap())
}
fn action(b: &mut DesktopBridge, id: &str) -> Value {
    let mut ctx = context(b);
    if !ctx["editor"].is_null() {
        ctx["view"] = Value::Null;
        ctx["sheet"] = Value::Null;
    }
    let r = json!({"type":"action","context":ctx,"action":id,"input":snap(b)["next_input"]});
    call(b, r).unwrap()
}
fn appearance(b: &mut DesktopBridge, changes: Value) -> Result<Value, ecad_bridge::BridgeError> {
    let mut ctx = context(b);
    ctx["selection"] = json!([{"kind":"label","id":format!("{:032x}",1)}]);
    call(
        b,
        json!({"type":"edit_appearance","context":ctx,"changes":changes}),
    )
}
#[test]
fn all_text_attributes_persist_inherit_and_undo_exactly_without_changing_legacy_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("text.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.save_as(&path).unwrap();
    let original = std::fs::read_to_string(&path).unwrap();
    let changes = json!({"font_family":"serif","text_height":"4200","drawing_colour":"#cc4411","text_bold":"true","text_italic":"true","text_horizontal":"right","text_vertical":"bottom"});
    appearance(&mut b, changes.clone()).unwrap();
    let scene = snap(&b)["scene"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["target"]["kind"] == "label")
        .unwrap()
        .clone();
    assert_eq!(
        scene["text_format"],
        json!({"bold":true,"italic":true,"horizontal":"right","vertical":"bottom"})
    );
    action(&mut b, "document.save");
    let stored: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(stored["schema_version"], 16);
    let mut loaded = DesktopBridge::from_path(&path).unwrap();
    assert_eq!(snap(&loaded)["scene"], snap(&b)["scene"]);
    let before = snap(&loaded);
    assert!(
        appearance(
            &mut loaded,
            json!({"font_family":"Arial","text_horizontal":"diagonal"})
        )
        .is_err()
    );
    assert_eq!(snap(&loaded)["revision"], before["revision"]);
    let mut forged = stored.clone();
    forged["schema_version"] = 13.into();
    assert!(ecad_adapters::decode_project(&forged.to_string()).is_err());
    appearance(
        &mut loaded,
        json!({"text_bold":null,"text_italic":null,"text_horizontal":null,"text_vertical":null}),
    )
    .unwrap();
    action(&mut loaded, "document.undo");
    assert_eq!(snap(&loaded)["scene"], before["scene"]);
    action(&mut b, "document.undo");
    action(&mut b, "document.save");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    // View overrides and project defaults follow the same per-property resolution as fonts.
    let mut inherited: Value = serde_json::from_str(&original).unwrap();
    inherited["schema_version"] = 16.into();
    inherited["drawing"]["settings"]["base"]["text_format"] =
        json!({"bold":true,"italic":false,"horizontal":"center","vertical":"top"});
    inherited["drawing"]["views"][0]["overrides"]["text_format"] =
        json!({"bold":false,"italic":null,"horizontal":null,"vertical":"middle"});
    let inherited_path = dir.path().join("inherited.json");
    std::fs::write(&inherited_path, inherited.to_string()).unwrap();
    let mut inherited = DesktopBridge::from_path(&inherited_path).unwrap();
    appearance(&mut inherited, json!({"text_bold":"false"})).unwrap();
    assert_eq!(snap(&inherited)["dirty"], true); // Equal-valued explicit false still records intent.
    action(&mut inherited, "document.undo");
    assert_eq!(snap(&inherited)["dirty"], false);
}
#[test]
fn template_artwork_uses_the_same_attributes_and_versions_them_without_rewriting_published_bodies()
{
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("templates.json");
    let mut b = DesktopBridge::demo().unwrap();
    b.configure_template_store(&library).unwrap();
    action(&mut b, "library.templates");
    let s = snap(&b);
    let v = &s["template_editor"]["variants"][0];
    let mut ctx = context(&b);
    ctx["view"] = Value::Null;
    ctx["sheet"] = Value::Null;
    let format = json!({"bold":true,"italic":true,"horizontal":"center","vertical":"middle"});
    let graphic = json!({"id":"ffffffffffffffffffffffffffffffff","kind":"text","bounds":["25000","25000","1","1"],"font":"serif","text_height":"4000","stroke_width":"250","colour":"#cc4411","contents":[{"kind":"literal","value":"Shared\ntext"}],"points":[],"text_format":format});
    let proposal = json!({"variant":v["id"],"name":v["name"],"paper":v["paper"],"content":v["content"],"cell":null,"graphics":[graphic]});
    let r = json!({"type":"template_operation","context":ctx,"action":"template.properties.apply","source":null,"values":proposal,"input":s["next_input"]});
    call(&mut b, r).unwrap();
    assert_eq!(
        snap(&b)["template_editor"]["variants"][0]["graphics"][0]["text_format"],
        format
    );
    action(&mut b, "document.save");
    let stored: Value = serde_json::from_slice(&std::fs::read(&library).unwrap()).unwrap();
    let variants: Vec<_> = stored["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|r| r["variants"].as_array().unwrap())
        .collect();
    let styled = variants.iter().find(|v| v["schema_version"] == 8).unwrap();
    let mut forged = (*styled).clone();
    forged["schema_version"] = 7.into();
    assert!(ecad_adapters::decode_template_variant(&forged.to_string()).is_err());
    let published_bytes = std::fs::read(&library).unwrap();
    action(&mut b, "document.undo");
    assert!(
        snap(&b)["template_editor"]["variants"][0]["graphics"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(std::fs::read(&library).unwrap(), published_bytes);
}
fn preview(b: &mut DesktopBridge, session: &Value, x: &str, y: &str) -> Value {
    call(b,json!({"type":"preview_path","session":session,"placement":{"x":x,"y":y,"exact":true,"suppressed":false,"candidate":null,"tolerance_um":0}})).unwrap()["path"].clone()
}
#[test]
fn sheet_rectangles_use_closed_exact_shared_vertices_and_one_undo_without_connectivity_changes() {
    let mut b = DesktopBridge::demo().unwrap();
    let before = snap(&b);
    let r = json!({"type":"begin_path","primitive":"rectangle","context":context(&b)});
    let draft = call(&mut b, r).unwrap()["path"].clone();
    let start = preview(&mut b, &draft["session"], "20000", "10000");
    call(
        &mut b,
        json!({"type":"add_path_vertex","token":start["token"]}),
    )
    .unwrap();
    let end = preview(&mut b, &draft["session"], "-10000", "-5000");
    assert_eq!(
        end["scene"][0]["points"],
        json!([
            [-10.0, -5.0],
            [20.0, -5.0],
            [20.0, 10.0],
            [-10.0, 10.0],
            [-10.0, -5.0]
        ])
    );
    let accepted = call(
        &mut b,
        json!({"type":"add_path_vertex","token":end["token"]}),
    )
    .unwrap()["path"]
        .clone();
    let commit =
        json!({"type":"commit_path","token":accepted["token"],"input":snap(&b)["next_input"]});
    call(&mut b, commit).unwrap();
    assert_eq!(
        snap(&b)["scene"].as_array().unwrap().len(),
        before["scene"].as_array().unwrap().len() + 1
    );
    action(&mut b, "document.undo");
    assert_eq!(snap(&b)["scene"], before["scene"]);
    let points = ecad_domain::GraphicPrimitive::Line
        .vertices(
            ecad_domain::DrawingPoint { x: i64::MIN, y: 0 },
            ecad_domain::DrawingPoint { x: i64::MAX, y: 0 },
        )
        .unwrap();
    assert_eq!(points[0].x, i64::MIN);
    assert_eq!(points[1].x, i64::MAX);
}
