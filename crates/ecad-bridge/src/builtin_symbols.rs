//! Stable generic connector choices; all sources remain independent of manufacturer declarations.
use ecad_domain::*;
/// Bounded connector presets use deterministic source and pin identities across projects.
pub(crate) fn connectors() -> Vec<SymbolRevision> {
    [1u128, 2, 3, 4, 8]
        .into_iter()
        .map(|count| {
            let base = u128::MAX - 1000 - count * 100;
            let reference = SymbolRef {
                definition: SymbolDefinitionId::new(base).expect("constant"),
                revision: SymbolRevisionId::new(base - 1).expect("constant"),
            };
            let point = |x, y| DrawingPoint { x, y };
            let height = (count as i64 + 1) * 5_000;
            let mut strokes = vec![vec![
                point(0, 0),
                point(15_000, 0),
                point(15_000, height),
                point(0, height),
                point(0, 0),
            ]];
            let mut pins = vec![];
            for n in 1..=count {
                let y = n as i64 * 5_000;
                strokes.push(vec![point(-5_000, y), point(5_000, y)]);
                pins.push(SymbolPin {
                    id: SymbolPinId::new(base - 10 - n).expect("constant"),
                    label: n.to_string(),
                    position: point(-5_000, y),
                });
            }
            SymbolRevision::new(
                reference,
                format!("Generic {count}-pin connector"),
                strokes,
                pins,
            )
            .expect("bounded geometry")
        })
        .chain([2u128, 3, 4, 8].into_iter().map(cable_connector))
        .collect()
}

fn cable_connector(count: u128) -> SymbolRevision {
    let base = u128::MAX - 10000 - count * 100;
    let point = |x, y| DrawingPoint { x, y };
    let content = SymbolContent::new(
        SymbolRef {
            definition: SymbolDefinitionId::new(base).expect("constant"),
            revision: SymbolRevisionId::new(base - 1).expect("constant"),
        },
        format!("Cable connector ({count} contacts)"),
        vec![
            vec![point(0, 0), point(5000, 0)],
            vec![
                point(5000, -5000),
                point(15000, -5000),
                point(15000, 5000),
                point(5000, 5000),
                point(5000, -5000),
            ],
        ],
        vec![],
    )
    .expect("bounded artwork")
    .with_connector_contacts(Some(count as u16))
    .expect("bounded contacts");
    SymbolRevision::from_content(content).expect("valid cable connector")
}
