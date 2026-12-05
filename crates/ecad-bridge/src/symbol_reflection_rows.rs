//! Reflect display projections without reflecting text glyphs or changing saved source bodies.
use crate::{dto::SceneRow, symbol_artwork::ShapeRow, symbol_workspace::SymbolPinRow};

fn pair(point: &mut [String; 2], axes: [bool; 2]) {
    for (value, mirrored) in point.iter_mut().zip(axes) {
        if mirrored {
            *value = value
                .parse::<i64>()
                .expect("exact symbol coordinate")
                .checked_neg()
                .expect("validated symbol reflection")
                .to_string();
        }
    }
}

pub(crate) fn pin(pin: &mut SymbolPinRow, axes: [bool; 2]) {
    pair(&mut pin.position, axes);
    pair(&mut pin.label_offset, axes);
    pin.facing = match (pin.facing.as_str(), axes) {
        ("left", [true, _]) => "right",
        ("right", [true, _]) => "left",
        ("up", [_, true]) => "down",
        ("down", [_, true]) => "up",
        _ => &pin.facing,
    }
    .into();
}

pub(crate) fn symbol(row: &mut SceneRow, mirrored: [bool; 2]) {
    let Some(symbol) = &mut row.symbol else {
        return;
    };
    let axes = [
        symbol.mirrored[0] ^ mirrored[0],
        symbol.mirrored[1] ^ mirrored[1],
    ];
    for point in symbol.strokes.iter_mut().chain(&mut symbol.leads).flatten() {
        for (value, mirror) in point.iter_mut().zip(axes) {
            if mirror && *value != 0.0 {
                *value = -*value;
            }
        }
    }
    for artwork in &mut symbol.artwork {
        match &mut artwork.shape {
            ShapeRow::Path { points } => {
                for p in points {
                    pair(p, axes);
                }
            }
            ShapeRow::Ellipse { a, b } => {
                pair(a, axes);
                pair(b, axes);
            }
            ShapeRow::Text { anchor, .. } => pair(anchor, axes),
        }
    }
    symbol.mirrored = mirrored;
}
