//! Actual connector/contact fixtures shared by the integration regressions.
use super::*;
pub(super) fn view(n: u128) -> ViewId {
    ViewId::new(n).unwrap()
}
pub(super) fn sid(n: u128) -> SymbolRepresentationId {
    SymbolRepresentationId::new(n).unwrap()
}
pub(super) fn cable() -> CableId {
    CableId::new(101).unwrap()
}
pub(super) fn body() -> Arc<SymbolRevision> {
    Arc::new(
        SymbolRevision::from_content(
            SymbolContent::new(
                SymbolRef {
                    definition: SymbolDefinitionId::new(99).unwrap(),
                    revision: SymbolRevisionId::new(99).unwrap(),
                },
                "Cable connector".into(),
                vec![vec![
                    DrawingPoint { x: 0, y: 0 },
                    DrawingPoint { x: 10000, y: 0 },
                ]],
                vec![],
            )
            .unwrap()
            .with_connector_contacts(Some(2))
            .unwrap(),
        )
        .unwrap(),
    )
}
pub(super) fn fixture() -> Project {
    let mut p = support::project();
    p.insert_drawing_view(DrawingView {
        id: view(2),
        name: "Detail".into(),
        overrides: Default::default(),
    })
    .unwrap();
    p.insert_symbol_revision(body()).unwrap();
    p.insert_symbol_revision(support::body()).unwrap();
    for n in [1, 2] {
        let d = if n == 2 {
            Device::new(
                DeviceId::new(n).unwrap(),
                "-X2",
                [
                    Terminal::new(TerminalId::new(21).unwrap(), "2").unwrap(),
                    Terminal::new(TerminalId::new(22).unwrap(), "1").unwrap(),
                ],
            )
            .unwrap()
        } else {
            support::device(n)
        };
        let g = Connector {
            id: ConnectorId::new(1).unwrap(),
            name: "ETH1".into(),
            contacts: d.terminals().map(|t| (t.id(), t.number().into())).collect(),
            unused: Default::default(),
            standalone: true,
            part: None,
        };
        p.insert_device(d.with_connectors(vec![g]).unwrap())
            .unwrap();
        let mut s = support::representation(
            n,
            n,
            DrawingPoint {
                x: n as i64 * 50000,
                y: 0,
            },
        );
        s.symbol = body().reference();
        s.pins.clear();
        s.connector = Some(ConnectorId::new(1).unwrap());
        p.insert_symbol_representation(s).unwrap();
        let mut detail = support::representation(
            n + 10,
            n,
            DrawingPoint {
                x: n as i64 * 50000,
                y: 0,
            },
        );
        detail.view = view(2);
        detail.connector = Some(ConnectorId::new(1).unwrap());
        p.insert_symbol_representation(detail).unwrap();
    }
    p.validate().unwrap();
    p
}
pub(super) fn create(d: &mut Document<JsonFile>, automatic: bool) {
    preview_connector_cable(
        d.session(),
        view(1),
        [sid(1), sid(2)],
        cable(),
        "-W1".into(),
        [1, 2].map(|n| ConductorId::new(n).unwrap()).into(),
        automatic,
    )
    .unwrap()
    .commit(d)
    .unwrap();
}
