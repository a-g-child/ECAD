//! Atomic definition-local edits over stable artwork/pin identities; no project topology is supplied.
use crate::*;
use ecad_domain::*;
use std::collections::BTreeSet;
pub(crate) fn apply(
    body: &SymbolContent,
    command: SymbolDraftCommand,
) -> Result<SymbolContent, ModelError> {
    let mut name = body.name().to_owned();
    let mut artwork = body.artwork().to_vec();
    let mut pins = body.pins().cloned().collect::<Vec<_>>();
    let mut presentation = body.presentation().clone();
    let path_id = |index: usize| {
        body.artwork()
            .iter()
            .filter(|a| matches!(a.shape, SymbolArtworkShape::Path(_)))
            .nth(index)
            .map(|a| a.id)
            .ok_or(SymbolError::MissingPath(index))
    };
    match command {
        SymbolDraftCommand::ConnectorContacts(count) => {
            return body.clone().with_connector_contacts(count);
        }
        SymbolDraftCommand::Name(n) => name = n,
        SymbolDraftCommand::AddPin(p) => pins.push(p),
        SymbolDraftCommand::RemovePin(id) => {
            if body.pin(id).is_none() {
                return Err(SymbolError::MissingPin(id).into());
            }
            pins.retain(|p| p.id != id);
            presentation.remove(&id);
        }
        SymbolDraftCommand::PinLabel(id, label) => {
            pins.iter_mut()
                .find(|p| p.id == id)
                .ok_or(SymbolError::MissingPin(id))?
                .label = label;
        }
        SymbolDraftCommand::Pin(id, position) => {
            pins.iter_mut()
                .find(|p| p.id == id)
                .ok_or(SymbolError::MissingPin(id))?
                .position = position;
        }
        SymbolDraftCommand::PinPresentation(id, p) => {
            if body.pin(id).is_none() {
                return Err(SymbolError::MissingPin(id).into());
            }
            presentation.insert(id, p);
        }
        SymbolDraftCommand::Primitive(id, primitive, a, b) => artwork.push(SymbolArtwork {
            corner_radii: [0; 4],
            line_pattern: None,
            id,
            shape: SymbolArtworkShape::Path(primitive.vertices(a, b)?),
        }),
        SymbolDraftCommand::InsertArtwork(a) => artwork.push(a),
        SymbolDraftCommand::Artwork(a) => {
            let id = a.id;
            *artwork
                .iter_mut()
                .find(|v| v.id == id)
                .ok_or(SymbolError::MissingArtwork(id))? = a;
        }
        SymbolDraftCommand::Path(index, points) => {
            let id = path_id(index)?;
            artwork
                .iter_mut()
                .find(|a| a.id == id)
                .expect("resolved path")
                .shape = SymbolArtworkShape::Path(points);
        }
        SymbolDraftCommand::RemovePath(index) => {
            let id = path_id(index)?;
            artwork.retain(|a| a.id != id);
        }
        SymbolDraftCommand::RemoveArtwork(id) => {
            if body.artwork_item(id).is_none() {
                return Err(SymbolError::MissingArtwork(id).into());
            }
            artwork.retain(|a| a.id != id);
        }
        SymbolDraftCommand::DuplicatePath(index, copy, delta) => {
            let source = body.artwork_item(path_id(index)?).expect("resolved path");
            let mut a = source.map_points(|p| p.translated(delta))?;
            a.id = copy;
            artwork.push(a);
        }
        SymbolDraftCommand::DuplicatePin(source, id, label, delta) => {
            let p = body.pin(source).ok_or(SymbolError::MissingPin(source))?;
            pins.push(SymbolPin {
                id,
                label,
                position: p.position.translated(delta)?,
            });
            presentation.insert(id, body.pin_presentation(source));
        }
        SymbolDraftCommand::Layout(selection, operation) => {
            let targets = checked(body, selection)?;
            let origins = targets
                .iter()
                .map(|t| {
                    (
                        *t,
                        match t {
                            SymbolElement::Pin(id) => body.pin(*id).expect("checked").position,
                            SymbolElement::Artwork(id) => {
                                body.artwork_item(*id).expect("checked").origin()
                            }
                        },
                    )
                })
                .collect();
            let destinations =
                crate::layout::layout_destinations(&origins, operation).map_err(|e| match e {
                    LayoutError::Model(e) => e,
                    _ => SymbolError::InvalidArtwork.into(),
                })?;
            for target in targets {
                let after = destinations[&target];
                let before = origins[&target];
                let map = |p: DrawingPoint| -> Result<DrawingPoint, DrawingError> {
                    if let LayoutOperation::Transform(t) = operation {
                        t.point(p)
                    } else {
                        Ok(DrawingPoint {
                            x: i64::try_from(
                                i128::from(p.x) + i128::from(after.x) - i128::from(before.x),
                            )
                            .map_err(|_| DrawingError::CoordinateOverflow)?,
                            y: i64::try_from(
                                i128::from(p.y) + i128::from(after.y) - i128::from(before.y),
                            )
                            .map_err(|_| DrawingError::CoordinateOverflow)?,
                        })
                    }
                };
                match target {
                    SymbolElement::Pin(id) => {
                        pins.iter_mut()
                            .find(|p| p.id == id)
                            .expect("checked")
                            .position = after;
                        if let LayoutOperation::Transform(t) = operation {
                            presentation.insert(id, body.pin_presentation(id).with_transform(t)?);
                        }
                    }
                    SymbolElement::Artwork(id) => {
                        let a = artwork.iter_mut().find(|a| a.id == id).expect("checked");
                        *a = a.map_points(map)?;
                    }
                }
            }
        }
        SymbolDraftCommand::Move(selection, delta) => {
            for target in checked(body, selection)? {
                match target {
                    SymbolElement::Pin(id) => {
                        let p = pins.iter_mut().find(|p| p.id == id).expect("checked");
                        p.position = p.position.translated(delta)?;
                    }
                    SymbolElement::Artwork(id) => {
                        let a = artwork.iter_mut().find(|a| a.id == id).expect("checked");
                        *a = a.map_points(|p| p.translated(delta))?;
                    }
                }
            }
        }
        SymbolDraftCommand::Transform(selection, transform) => {
            for target in checked(body, selection)? {
                match target {
                    SymbolElement::Pin(id) => {
                        let p = pins.iter_mut().find(|p| p.id == id).expect("checked");
                        p.position = transform.point(p.position)?;
                        presentation
                            .insert(id, body.pin_presentation(id).with_transform(transform)?);
                    }
                    SymbolElement::Artwork(id) => {
                        let a = artwork.iter_mut().find(|a| a.id == id).expect("checked");
                        *a = a.map_points(|p| transform.point(p))?;
                    }
                }
            }
        }
        SymbolDraftCommand::Delete(selection) => {
            let selected = checked(body, selection)?;
            artwork.retain(|a| !selected.contains(&SymbolElement::Artwork(a.id)));
            pins.retain(|p| !selected.contains(&SymbolElement::Pin(p.id)));
            presentation.retain(|id, _| !selected.contains(&SymbolElement::Pin(*id)));
        }
        SymbolDraftCommand::Duplicate(mut selection, delta) => {
            selection.sort_by_key(|copy| match copy {
                SymbolDuplicate::Artwork { source, .. } => (
                    0,
                    body.artwork()
                        .iter()
                        .position(|a| a.id == *source)
                        .unwrap_or(usize::MAX),
                ),
                SymbolDuplicate::Pin { source, .. } => (
                    1,
                    body.pins()
                        .position(|p| p.id == *source)
                        .unwrap_or(usize::MAX),
                ),
            });
            let mut seen = BTreeSet::new();
            for item in selection {
                match item {
                    SymbolDuplicate::Artwork { source, copy } => {
                        if !seen.insert(SymbolElement::Artwork(source)) {
                            continue;
                        }
                        let a = body
                            .artwork_item(source)
                            .ok_or(SymbolError::MissingArtwork(source))?;
                        let mut a = a.map_points(|p| p.translated(delta))?;
                        a.id = copy;
                        artwork.push(a);
                    }
                    SymbolDuplicate::Pin {
                        source,
                        copy,
                        label,
                    } => {
                        if !seen.insert(SymbolElement::Pin(source)) {
                            continue;
                        }
                        let p = body.pin(source).ok_or(SymbolError::MissingPin(source))?;
                        pins.push(SymbolPin {
                            id: copy,
                            label,
                            position: p.position.translated(delta)?,
                        });
                        presentation.insert(copy, body.pin_presentation(source));
                    }
                }
            }
        }
        SymbolDraftCommand::Batch(commands) => {
            let mut next = body.clone();
            for command in commands {
                next = apply(&next, command)?;
            }
            return Ok(next);
        }
    }
    SymbolContent::from_artwork(body.reference(), name, artwork, pins, presentation)?
        .with_connector_contacts(body.connector_contacts())
}
fn checked(
    body: &SymbolContent,
    selection: Vec<SymbolElement>,
) -> Result<BTreeSet<SymbolElement>, ModelError> {
    if selection.is_empty() {
        return Err(SymbolError::InvalidArtwork.into());
    }
    let selection = selection.into_iter().collect::<BTreeSet<_>>();
    for target in &selection {
        match target {
            SymbolElement::Pin(id) => {
                body.pin(*id).ok_or(SymbolError::MissingPin(*id))?;
            }
            SymbolElement::Artwork(id) => {
                body.artwork_item(*id)
                    .ok_or(SymbolError::MissingArtwork(*id))?;
            }
        }
    }
    Ok(selection)
}
