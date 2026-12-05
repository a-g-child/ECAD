//! Inspector scope labels describe the real field owner; historical ancestry never implies a live lock.
use crate::dto::PropertyRow;
use ecad_domain::*;
pub(crate) fn scope(id: PropertyId) -> &'static str {
    use PropertyId::*;
    match id {
        Identity => "Stable identity",
        WireNumber => "Electrical occurrence parameter",
        SymbolTextColour | AnchorTerminal | RouteConductor | RouteAnchorA | RouteAnchorB
        | RouteMode | FontFamily | TextBold | TextItalic | TextHorizontal | TextVertical
        | TextHeight | LinePattern | StrokeWidth | DrawingColour | DrawingText
        | DrawingPosition | DrawingVertices | DrawingView | DrawingStyle => {
            "Drawing representation"
        }
        _ => "Electrical object",
    }
}
pub(crate) fn sources(project: &Project, selection: &[ObjectRef]) -> Vec<PropertyRow> {
    let mut sources = std::collections::BTreeSet::new();
    let mut applicable = 0;
    for target in selection {
        match *target {
            ObjectRef::Subsystem(root) => {
                if let Some(binding) = project.instance(root) {
                    applicable += 1;
                    sources.insert(format!("Pinned occurrence · {} · source {}. Source-owned structure is locked; root name/parent and wire numbers remain occurrence parameters.", root, binding.source()));
                } else if let Some(origin) = project.local_origin(root) {
                    applicable += 1;
                    sources.insert(format!("Local occurrence · {} · historical source {}. Editable local content; ancestry does not assert source correspondence.", root, origin.source()));
                }
            }
            ObjectRef::Symbol(id) => {
                if let Some(r) = project.symbol_representation(id) {
                    applicable += 1;
                    sources.insert(format!("Immutable symbol source {}@{} · equipment {}. Appearance and position affect this representation; source artwork requires an explicit definition edit and revision adoption.", r.symbol.definition, r.symbol.revision, r.device));
                }
            }
            _ => {}
        }
    }
    if sources.is_empty() {
        return vec![];
    }
    vec![PropertyRow {
        coordinates: None,
        sampled_fillet: false,
        arc: false,
        ellipse: false,
        corner_radii: None,
        artwork_vertices: None,
        choices: Vec::new(),
        axes: None,
        key: "source_ancestry".into(),
        label: "Source and ancestry".into(),
        kind: "reference".into(),
        display: sources.into_iter().collect::<Vec<_>>().join("\n"),
        value: None,
        mixed: false,
        editable: false,
        applicable,
        unsupported: selection.len() - applicable,
        restricted: applicable,
        origin: String::new(),
        reason:
            "Immutable source and historical provenance are separate from editable occurrence data"
                .into(),
        scope: "Source and ancestry".into(),
    }]
}
