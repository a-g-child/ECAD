//! Search metadata remains an exact registry projection, separate from availability and documents.
use ecad_app::ActionRegistry;
use ecad_bridge::DesktopBridge;
use serde_json::Value;

#[test]
fn every_action_projects_registry_descriptions_categories_and_search_terms() {
    let bridge = DesktopBridge::demo().unwrap();
    let before = serde_json::to_value(bridge.snapshot()).unwrap();
    let actions = before["snapshot"]["actions"].as_array().unwrap();
    let registry = ActionRegistry::builtins();
    assert_eq!(actions.len(), registry.definitions().len());
    for definition in registry.definitions() {
        let row = actions
            .iter()
            .find(|row| row["id"] == definition.id.as_str())
            .unwrap();
        assert_eq!(row["label"], definition.label);
        assert_eq!(row["description"], definition.description);
        assert_eq!(row["category"], definition.category);
        assert_eq!(
            row["search_terms"],
            serde_json::to_value(&definition.search_terms).unwrap()
        );
        assert!(row["enabled"].is_boolean());
    }
    let after: Value = serde_json::to_value(bridge.snapshot()).unwrap();
    assert_eq!(after, before);
    let scoped = actions
        .iter()
        .find(|row| row["id"] == "symbol.selection.arrange")
        .unwrap();
    assert_eq!(scoped["enabled"], false);
    assert_eq!(scoped["reason"], "NoDocument");
}
