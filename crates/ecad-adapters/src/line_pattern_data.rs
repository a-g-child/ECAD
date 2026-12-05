//! Feature detection for versioned stroke-pattern persistence.
use ecad_domain::*;
pub(crate) fn contains(value: &serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(fields) => {
            fields.contains_key("line_pattern") || fields.values().any(contains)
        }
        serde_json::Value::Array(values) => values.iter().any(contains),
        _ => false,
    }
}
pub(crate) fn project_has_patterns(project: &Project) -> bool {
    let d = project.drawing();
    let s = d.settings();
    s.base.line_pattern != LinePattern::Solid
        || [&s.text_creation, &s.stroke_creation, &s.route_creation]
            .iter()
            .any(|a| a.overrides.line_pattern.is_some())
        || d.styles().any(|s| s.patch().line_pattern.is_some())
        || d.views().any(|v| v.overrides.line_pattern.is_some())
        || d.polylines()
            .any(|p| p.appearance.overrides.line_pattern.is_some())
        || d.routes()
            .any(|r| r.appearance.overrides.line_pattern.is_some())
        || project
            .symbol_representations()
            .any(|s| s.appearance.overrides.line_pattern.is_some())
        || project
            .connection_labels()
            .any(|l| l.appearance.overrides.line_pattern.is_some())
        || project.symbol_revisions().any(symbol_has_patterns)
        || project.template_revisions().any(|r| {
            r.variants().any(|v| {
                v.layout()
                    .graphics()
                    .iter()
                    .any(|g| g.line_pattern != LinePattern::Solid)
            })
        })
}
pub(crate) fn symbol_has_patterns(body: &SymbolRevision) -> bool {
    body.artwork().iter().any(|a| a.line_pattern.is_some())
}
