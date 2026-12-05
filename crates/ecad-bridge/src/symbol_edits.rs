//! Strict edit DTOs keep symbol-local paths and pins separate from project drawing objects.
use crate::{controller::DesktopBridge, dto::*};
use ecad_app::*;
use ecad_domain::*;
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, tag = "kind", rename_all = "snake_case")]
enum Edit {
    ConnectorContacts {
        count: Option<u16>,
    },
    Polygon {
        start: [String; 2],
        end: [String; 2],
        sides: u8,
    },
    Circle {
        start: [String; 2],
        end: [String; 2],
    },
    Ellipse {
        start: [String; 2],
        end: [String; 2],
    },
    Text {
        position: [String; 2],
        content: String,
    },
    NewPath {
        points: Vec<[String; 2]>,
    },
    IdentifiedPath {
        id: String,
        points: Vec<[String; 2]>,
    },
    Artwork {
        #[serde(default)]
        corner_radii: Option<[String; 4]>,
        line_pattern: Option<String>,
        id: Option<String>,
        shape: crate::symbol_artwork::ShapeRow,
    },
    RemoveArtwork {
        id: String,
    },
    MoveSelection {
        position: [String; 2],
        origin: [String; 2],
    },
    Arrange {
        operation: String,
        values: [String; 2],
    },
    PinLabelPosition {
        pin: String,
        position: [String; 2],
    },
    PinPosition {
        pin: String,
        position: [String; 2],
    },
    PathGeometry {
        path: usize,
        points: Vec<[String; 2]>,
    },
    AddPin {
        label: String,
        position: [String; 2],
    },
    RemovePin {
        pin: String,
    },
    Properties {
        name: String,
        connection_mode: Option<String>,
        contact_count: Option<u16>,
        label: Option<String>,
        pin: Option<String>,
        position: Option<[String; 2]>,
        path: Option<usize>,
        points: Option<Vec<[String; 2]>>,
        facing: Option<String>,
        lead_length: Option<String>,
        marker: Option<String>,
        label_offset: Option<[String; 2]>,
        artwork: Option<Box<crate::symbol_artwork::ArtworkRow>>,
    },
    Primitive {
        primitive: String,
        start: [String; 2],
        end: [String; 2],
    },
    RemovePath {
        path: usize,
    },
}
fn point(p: [String; 2]) -> Result<DrawingPoint, BridgeError> {
    Ok(DrawingPoint {
        x: p[0]
            .parse()
            .map_err(|e| BridgeError::new("coordinate", e))?,
        y: p[1]
            .parse()
            .map_err(|e| BridgeError::new("coordinate", e))?,
    })
}
impl DesktopBridge {
    pub(crate) fn symbol_edit(
        &mut self,
        captured: serde_json::Value,
        value: serde_json::Value,
        input: String,
    ) -> Result<Response, BridgeError> {
        let context = self.context(captured)?;
        if !context.symbol_editor {
            return Err(BridgeError::new(
                "symbol",
                "Choose the active symbol editor",
            ));
        }
        if value["kind"] == "save_as_new" {
            return self.submit_symbol_copy(context, value, input);
        }
        let command = parse(
            value,
            &context,
            self.symbols.current.draft.as_ref().expect("active draft"),
        )?;
        let action = match command {
            SymbolDraftCommand::AddPin(_) => "symbol.pin.add",
            SymbolDraftCommand::RemovePin(_) => "symbol.pin.remove",
            _ => "symbol.apply",
        };
        self.invoke(ActionInvocation {
            input_id: crate::controller::input_id(&input)?,
            action: ActionId::new(action).expect("registered"),
            source: InvocationSource::Toolbar,
            repeat: false,
            context,
            parameters: ActionParameters::SymbolEdit(command),
        })
    }
}

fn parse(
    value: serde_json::Value,
    context: &ActionContext,
    draft: &SymbolDraft,
) -> Result<SymbolDraftCommand, BridgeError> {
    let edit: Edit = serde_json::from_value(value).map_err(|e| BridgeError::new("symbol", e))?;
    let command = match edit {
        Edit::ConnectorContacts { count } => SymbolDraftCommand::ConnectorContacts(count),
        Edit::Polygon { start, end, sides } => SymbolDraftCommand::InsertArtwork(SymbolArtwork {
            corner_radii: [0; 4],
            line_pattern: None,
            id: ecad_adapters::RandomIds::symbol_artwork()
                .map_err(|e| BridgeError::new("identity", e))?,
            shape: SymbolArtworkShape::Path(
                regular_polygon(point(start)?, point(end)?, sides)
                    .map_err(|e| BridgeError::new("polygon", e))?,
            ),
        }),
        Edit::Circle { start, end } => SymbolDraftCommand::InsertArtwork(SymbolArtwork {
            corner_radii: [0; 4],
            line_pattern: None,
            id: ecad_adapters::RandomIds::symbol_artwork()
                .map_err(|e| BridgeError::new("identity", e))?,
            shape: SymbolArtworkShape::circle(point(start)?, point(end)?)
                .map_err(|e| BridgeError::new("symbol", e))?,
        }),
        Edit::Ellipse { start, end } => SymbolDraftCommand::InsertArtwork(SymbolArtwork {
            corner_radii: [0; 4],
            line_pattern: None,
            id: ecad_adapters::RandomIds::symbol_artwork()
                .map_err(|e| BridgeError::new("identity", e))?,
            shape: SymbolArtworkShape::Ellipse {
                a: point(start)?,
                b: point(end)?,
            },
        }),
        Edit::Text { position, content } => SymbolDraftCommand::InsertArtwork(SymbolArtwork {
            corner_radii: [0; 4],
            line_pattern: None,
            id: ecad_adapters::RandomIds::symbol_artwork()
                .map_err(|e| BridgeError::new("identity", e))?,
            shape: SymbolArtworkShape::Text(SymbolText {
                anchor: point(position)?,
                content,
                font: "sans-serif".into(),
                height: 2500,
                colour: [52, 60, 67],
                format: TextFormat::default(),
            }),
        }),
        Edit::NewPath { points } => SymbolDraftCommand::InsertArtwork(SymbolArtwork {
            corner_radii: [0; 4],
            line_pattern: None,
            id: ecad_adapters::RandomIds::symbol_artwork()
                .map_err(|e| BridgeError::new("identity", e))?,
            shape: SymbolArtworkShape::Path(
                points.into_iter().map(point).collect::<Result<_, _>>()?,
            ),
        }),
        Edit::IdentifiedPath { id, points } => SymbolDraftCommand::Artwork(SymbolArtwork {
            corner_radii: draft
                .body()
                .artwork()
                .iter()
                .find(|a| a.id.to_string() == id)
                .map_or([0; 4], |a| a.corner_radii),
            line_pattern: draft
                .body()
                .artwork()
                .iter()
                .find(|a| a.id.to_string() == id)
                .and_then(|a| a.line_pattern),
            id: id.parse().map_err(|e| BridgeError::new("identity", e))?,
            shape: SymbolArtworkShape::Path(
                points.into_iter().map(point).collect::<Result<_, _>>()?,
            ),
        }),
        Edit::Artwork {
            id,
            shape,
            corner_radii,
            line_pattern,
        } => {
            let create = id.is_none();
            let id = match id {
                Some(id) => id,
                None => ecad_adapters::RandomIds::symbol_artwork()
                    .map_err(|e| BridgeError::new("identity", e))?
                    .to_string(),
            };
            let line_pattern = line_pattern.or_else(|| {
                draft
                    .body()
                    .artwork()
                    .iter()
                    .find(|a| a.id.to_string() == id)
                    .and_then(|a| a.line_pattern.map(|p| p.key().into()))
            });
            let object = crate::symbol_artwork::ArtworkRow {
                corner_radii,
                id,
                shape,
                line_pattern,
            }
            .try_into()?;
            if create {
                SymbolDraftCommand::InsertArtwork(object)
            } else {
                SymbolDraftCommand::Artwork(object)
            }
        }
        Edit::RemoveArtwork { id } => SymbolDraftCommand::RemoveArtwork(
            id.parse().map_err(|e| BridgeError::new("identity", e))?,
        ),
        Edit::MoveSelection { position, origin } => SymbolDraftCommand::Move(
            symbol_elements(context, draft).map_err(|e| BridgeError::new("symbol", e))?,
            {
                let p = point(position)?;
                let o = point(origin)?;
                DrawingPoint {
                    x: p.x
                        .checked_sub(o.x)
                        .ok_or_else(|| BridgeError::new("coordinate", "Movement overflow"))?,
                    y: p.y
                        .checked_sub(o.y)
                        .ok_or_else(|| BridgeError::new("coordinate", "Movement overflow"))?,
                }
            },
        ),
        Edit::Arrange { operation, values } => {
            let p = point(values)?;
            let op = match operation.as_str() {
                "move" => LayoutOperation::Translate(p),
                "rotate" => LayoutOperation::Transform(DrawingTransform::Rotate {
                    pivot: p,
                    turn: QuarterTurn::Positive90,
                }),
                "mirror_x" => LayoutOperation::Transform(DrawingTransform::Mirror {
                    pivot: p,
                    axis: MirrorAxis::Vertical,
                }),
                "mirror_y" => LayoutOperation::Transform(DrawingTransform::Mirror {
                    pivot: p,
                    axis: MirrorAxis::Horizontal,
                }),
                "align_x" => LayoutOperation::Align {
                    axis: LayoutAxis::X,
                    coordinate_um: p.x,
                },
                "align_y" => LayoutOperation::Align {
                    axis: LayoutAxis::Y,
                    coordinate_um: p.y,
                },
                "distribute_x" => LayoutOperation::Distribute(LayoutAxis::X),
                "distribute_y" => LayoutOperation::Distribute(LayoutAxis::Y),
                _ => return Err(BridgeError::new("symbol", "Unknown arrange operation")),
            };
            SymbolDraftCommand::Layout(
                symbol_elements(context, draft).map_err(|e| BridgeError::new("symbol", e))?,
                op,
            )
        }
        Edit::PinLabelPosition { pin, position } => {
            let id = pin.parse().map_err(|e| BridgeError::new("pin", e))?;
            let pin = draft
                .body()
                .pin(id)
                .ok_or_else(|| BridgeError::new("pin", "Pin no longer exists"))?;
            let position = point(position)?;
            let label_offset = DrawingPoint {
                x: i64::try_from(i128::from(position.x) - i128::from(pin.position.x))
                    .map_err(|e| BridgeError::new("pin", e))?,
                y: i64::try_from(i128::from(position.y) - i128::from(pin.position.y))
                    .map_err(|e| BridgeError::new("pin", e))?,
            };
            SymbolDraftCommand::PinPresentation(
                id,
                SymbolPinPresentation {
                    label_offset,
                    ..draft.body().pin_presentation(id)
                },
            )
        }
        Edit::PinPosition { pin, position } => SymbolDraftCommand::Pin(
            pin.parse().map_err(|e| BridgeError::new("pin", e))?,
            point(position)?,
        ),
        Edit::PathGeometry { path, points } => SymbolDraftCommand::Path(
            path,
            points.into_iter().map(point).collect::<Result<_, _>>()?,
        ),
        Edit::AddPin { label, position } => SymbolDraftCommand::AddPin(SymbolPin {
            id: ecad_adapters::RandomIds::symbol_pin()
                .map_err(|e| BridgeError::new("identity", e))?,
            label,
            position: point(position)?,
        }),
        Edit::RemovePin { pin } => {
            SymbolDraftCommand::RemovePin(pin.parse().map_err(|e| BridgeError::new("pin", e))?)
        }
        Edit::Primitive {
            primitive,
            start,
            end,
        } => SymbolDraftCommand::Primitive(
            ecad_adapters::RandomIds::symbol_artwork()
                .map_err(|e| BridgeError::new("identity", e))?,
            match primitive.as_str() {
                "line" => GraphicPrimitive::Line,
                "rectangle" => GraphicPrimitive::Rectangle,
                _ => return Err(BridgeError::new("symbol", "Choose line or rectangle")),
            },
            point(start)?,
            point(end)?,
        ),
        Edit::RemovePath { path } => SymbolDraftCommand::RemovePath(path),
        Edit::Properties {
            connection_mode,
            contact_count,
            label,
            name,
            pin,
            position,
            path,
            points,
            facing,
            lead_length,
            marker,
            label_offset,
            artwork,
        } => {
            let mut commands = vec![SymbolDraftCommand::Name(name)];
            if let Some(mode) = connection_mode {
                let count = match mode.as_str() {
                    "detailed" => None,
                    "cable" => Some(contact_count.ok_or_else(|| {
                        BridgeError::new("connector", "Choose the connector contact count")
                    })?),
                    _ => {
                        return Err(BridgeError::new(
                            "connector",
                            "Choose detailed pins or a cable connector",
                        ));
                    }
                };
                commands.push(SymbolDraftCommand::ConnectorContacts(count));
            }
            if let Some(a) = artwork {
                commands.push(SymbolDraftCommand::Artwork((*a).try_into()?));
            }
            match (pin, position) {
                (Some(id), Some(p)) => {
                    let id = id.parse().map_err(|e| BridgeError::new("pin", e))?;
                    commands.push(SymbolDraftCommand::Pin(id, point(p)?));
                    if facing.is_some()
                        || lead_length.is_some()
                        || marker.is_some()
                        || label_offset.is_some()
                    {
                        let current = draft.body().pin_presentation(id);
                        commands.push(SymbolDraftCommand::PinPresentation(
                            id,
                            SymbolPinPresentation {
                                facing: facing
                                    .as_deref()
                                    .map(PinFacing::parse)
                                    .transpose()
                                    .map_err(|e| BridgeError::new("pin", e))?
                                    .unwrap_or(current.facing),
                                lead_length: lead_length
                                    .as_deref()
                                    .map(str::parse)
                                    .transpose()
                                    .map_err(|e| BridgeError::new("pin", e))?
                                    .unwrap_or(current.lead_length),
                                marker: marker
                                    .as_deref()
                                    .map(PinMarker::parse)
                                    .transpose()
                                    .map_err(|e| BridgeError::new("pin", e))?
                                    .unwrap_or(current.marker),
                                label_offset: label_offset
                                    .map(point)
                                    .transpose()?
                                    .unwrap_or(current.label_offset),
                            },
                        ));
                    }
                    if let Some(label) = label {
                        commands.push(SymbolDraftCommand::PinLabel(id, label));
                    }
                }
                (None, None) => {}
                _ => {
                    return Err(BridgeError::new(
                        "pin",
                        "Provide both pin identity and position",
                    ));
                }
            }
            match (path, points) {
                (Some(index), Some(points)) => commands.push(SymbolDraftCommand::Path(
                    index,
                    points.into_iter().map(point).collect::<Result<_, _>>()?,
                )),
                (None, None) => {}
                _ => {
                    return Err(BridgeError::new(
                        "path",
                        "Provide both whole-path index and vertices",
                    ));
                }
            }
            SymbolDraftCommand::Batch(commands)
        }
    };

    Ok(command)
}

#[path = "symbol_preview.rs"]
mod preview;
pub(crate) use preview::SymbolPrimitiveRow;
