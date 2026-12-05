//! Recreate exact sheet appearance and geometry, remapping internal drawing bindings.
use super::*;

pub(super) fn append(
    clip: &SheetClipboard,
    view: ViewId,
    delta: DrawingPoint,
    map: &CopiedElectrical,
    ids: IdSource<'_>,
    commands: &mut Vec<Command>,
    selected: &mut Vec<ObjectRef>,
) -> PasteResult<()> {
    let p = &clip.source;
    let d = p.drawing();
    let mut symbols = BTreeMap::new();
    let mut anchors = BTreeMap::new();
    let translate = |points: &mut Vec<DrawingPoint>| -> Result<(), DrawingError> {
        for point in points {
            *point = point.translated(delta)?;
        }
        Ok(())
    };
    for target in &clip.objects {
        let new = match *target {
            ObjectRef::Symbol(id) => {
                let mut s = p.symbol_representation(id).unwrap().clone();
                commands.push(
                    SymbolCommand::InsertRevision(
                        p.symbol_revision(s.symbol)
                            .expect("bundled revision")
                            .clone()
                            .into(),
                    )
                    .into(),
                );
                s.id = SymbolRepresentationId::new(ids()?)?;
                symbols.insert(id, s.id);
                s.device = map.devices[&s.device];
                s.overview_device = s.overview_device.map(|d| map.devices[&d]);
                s.origin = s.origin.translated(delta)?;
                s.view = view;
                let mut captions = BTreeMap::new();
                for pin in s.pins.values_mut() {
                    pin.terminal = map.terminals[&pin.terminal];
                    let old = pin.anchor;
                    pin.anchor = AnchorId::new(ids()?)?;
                    anchors.insert(old, pin.anchor);
                    let offset = d.terminal_anchor(old).unwrap().label_offset;
                    if offset != DrawingPoint::default() {
                        captions.insert(pin.anchor, offset);
                    }
                }
                let result = ObjectRef::Symbol(s.id);
                commands.push(
                    SymbolCommand::RestoreRepresentation {
                        value: Box::new(s),
                        captions,
                    }
                    .into(),
                );
                result
            }
            ObjectRef::Anchor(id) => {
                let mut a = d.terminal_anchor(id).unwrap().clone();
                a.id = AnchorId::new(ids()?)?;
                anchors.insert(id, a.id);
                a.view = view;
                a.position = a.position.translated(delta)?;
                a.terminal = map.terminals[&a.terminal];
                let result = ObjectRef::Anchor(a.id);
                commands.push(Command::Route(RouteCommand::InsertAnchor(a)));
                result
            }
            ObjectRef::Label(id) => {
                let mut a = d.label(id).unwrap().clone();
                a.view = view;
                a.id = LabelId::new(ids()?)?;
                a.position = a.position.translated(delta)?;
                let result = ObjectRef::Label(a.id);
                commands.push(Command::Drawing(DrawingCommand::InsertLabel(a)));
                result
            }
            ObjectRef::Picture(id) => {
                let mut a = d.picture(id).unwrap().clone();
                a.view = view;
                a.id = PictureId::new(ids()?)?;
                a.position = a.position.translated(delta)?;
                let result = ObjectRef::Picture(a.id);
                commands.push(Command::Drawing(DrawingCommand::InsertPicture(a)));
                result
            }
            ObjectRef::Polyline(id) => {
                let mut a = d.polyline(id).unwrap().clone();
                a.view = view;
                a.id = PolylineId::new(ids()?)?;
                translate(&mut a.points)?;
                let result = ObjectRef::Polyline(a.id);
                commands.push(Command::Drawing(DrawingCommand::InsertPolyline(a)));
                result
            }
            _ => continue,
        };
        selected.push(new);
    }
    for target in &clip.objects {
        match *target {
            ObjectRef::Route(id) => {
                let mut r = d.route(id).unwrap().clone();
                r.id = RouteId::new(ids()?)?;
                r.view = view;
                r.conductor = map.wires[&r.conductor];
                r.anchors = r.anchors.map(|a| a.and_then(|k| anchors.get(&k).copied()));
                translate(&mut r.points)?;
                selected.push(ObjectRef::Route(r.id));
                commands.push(Command::Route(RouteCommand::Insert(r)));
            }
            ObjectRef::Cable(id) => {
                let mut l = p.symbol_cable_link(clip.view, id).unwrap().clone();
                l.cable = map.cables[&id];
                l.view = view;
                l.a = symbols[&l.a];
                l.b = symbols[&l.b];
                translate(&mut l.points)?;
                selected.push(ObjectRef::Cable(l.cable));
                commands.push(Command::SymbolCableLink {
                    view,
                    cable: l.cable,
                    link: Some(l),
                });
            }
            _ => {}
        }
    }
    Ok(())
}

/// Reinstall captured named styles if the user removed their original objects and definitions.
pub(super) fn missing_styles(clip: &SheetClipboard, dest: &Project) -> Vec<Command> {
    let source = &clip.source;
    let drawing = source.drawing();
    let mut styles = BTreeSet::new();
    for target in &clip.objects {
        let style = match *target {
            ObjectRef::Symbol(id) => {
                let symbol = source.symbol_representation(id).unwrap();
                styles.extend(symbol.text_appearance.style);
                symbol.appearance.style
            }
            ObjectRef::Label(id) => drawing.label(id).unwrap().appearance.style,
            ObjectRef::Polyline(id) => drawing.polyline(id).unwrap().appearance.style,
            ObjectRef::Route(id) => drawing.route(id).unwrap().appearance.style,
            ObjectRef::Cable(id) => {
                source
                    .symbol_cable_link(clip.view, id)
                    .unwrap()
                    .appearance
                    .style
            }
            _ => None,
        };
        styles.extend(style);
    }
    styles
        .into_iter()
        .filter(|id| dest.drawing().style(*id).is_none())
        .map(|id| {
            Command::Drawing(DrawingCommand::InsertStyle(
                drawing.style(id).expect("referenced style").clone(),
            ))
        })
        .collect()
}
