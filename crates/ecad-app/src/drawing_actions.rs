//! Drawing authoring/delete registrations, preserving stable existing placement identities.
use crate::*;
pub(crate) fn register(registry: &mut ActionRegistry) {
    crate::symbol_library_actions::register(registry);
    crate::manufacturer_library_actions::register(registry);
    crate::cable_library_actions::register(registry);
    crate::symbol_editor_actions::register(registry);
    for (id, label, description, handler) in [
        (
            "drawing.selection.copy",
            "Copy",
            "Copy selected drawing objects",
            ActionHandler::CopySelection,
        ),
        (
            "drawing.selection.paste",
            "Paste",
            "Place independent copies with new designations",
            ActionHandler::PasteSelection,
        ),
        (
            "drawing.connectors.edit",
            "Connectors and cable attachments",
            "Declare equipment ports, connect cables and manage unused contacts",
            ActionHandler::Connectors,
        ),
        (
            "drawing.conductor.termination",
            "Review wire endpoints",
            "Explicitly reconnect or disconnect one conductor end and resolve every affected view",
            ActionHandler::ReviewTermination,
        ),
        (
            "drawing.templates.update",
            "Review template revision",
            "Review an exact saved template revision and update only chosen sheets",
            ActionHandler::AdoptTemplateRevision,
        ),
        (
            "drawing.symbol.update",
            "Review symbol revision",
            "Review another saved revision and explicit pin mappings for selected symbols",
            ActionHandler::AdoptSymbolRevision,
        ),
        (
            "drawing.grid.toggle",
            "Toggle drawing grid",
            "Show or hide the drawing grid without changing snapping",
            ActionHandler::DrawingGrid { settings: false },
        ),
        (
            "drawing.grid.settings",
            "Drawing grid settings",
            "Set visual grid spacing and pointer grid snapping",
            ActionHandler::DrawingGrid { settings: true },
        ),
        (
            "drawing.route.edit_segment",
            "Edit wire path",
            "Move selected wire segments together or edit a segment or vertex while keeping pin connections fixed",
            ActionHandler::EditRouteSegment,
        ),
        (
            "drawing.device.place",
            "Place symbol",
            "Choose a saved or generic symbol and place a new device on the active drawing sheet",
            ActionHandler::PlaceSymbol,
        ),
        (
            "drawing.symbol.place",
            "Place existing device representation",
            "Place another symbol of existing equipment",
            ActionHandler::PlaceSymbol,
        ),
        (
            "drawing.cable.create",
            "Draw cable",
            "Draw an overview cable between single-contact symbols",
            ActionHandler::DrawCable,
        ),
        (
            "drawing.connection.convert",
            "Convert wire or cable",
            "Convert the selected single-contact wire or overview cable",
            ActionHandler::ConvertConnection,
        ),
        (
            "drawing.conductor.create",
            "Draw wire",
            "Draw wires between terminal pins or cables between connector symbols; join floating wires or branch with junctions",
            ActionHandler::ConnectTerminals,
        ),
        (
            "drawing.selection.delete",
            "Delete selection",
            "Delete selected equipment and wires from the project and every drawing; Undo restores them",
            ActionHandler::DeleteDrawing,
        ),
        (
            "drawing.selection.remove_from_drawing",
            "Remove from drawing",
            "Remove selected representations and touching paths from this view, keeping the electrical objects",
            ActionHandler::RemoveDrawing,
        ),
    ] {
        let defaults = if handler == ActionHandler::DeleteDrawing {
            DefaultBindings::Suggested(
                [NamedKey::Delete, NamedKey::Backspace]
                    .into_iter()
                    .map(|key| ScopedShortcut {
                        scope: BindingScope::Canvas,
                        sequence: KeySequence::new(vec![ShortcutChord {
                            key: ShortcutKey::named(key),
                            modifiers: ShortcutModifiers::default(),
                        }])
                        .expect("binding"),
                    })
                    .collect(),
            )
        } else if matches!(
            handler,
            ActionHandler::CopySelection | ActionHandler::PasteSelection
        ) {
            let key = if handler == ActionHandler::CopySelection {
                'c'
            } else {
                'v'
            };
            DefaultBindings::Suggested(vec![ScopedShortcut {
                scope: BindingScope::Canvas,
                sequence: KeySequence::new(vec![ShortcutChord {
                    key: ShortcutKey::character(key).expect("letter"),
                    modifiers: ShortcutModifiers {
                        primary: true,
                        ..Default::default()
                    },
                }])
                .expect("binding"),
            }])
        } else {
            DefaultBindings::Unbound
        };
        registry
            .register(ActionDefinition {
                id: ActionId::new(id).expect("id"),
                label: label.into(),
                category: "Drawing".into(),
                description: description.into(),
                search_terms: vec![],
                scope: BindingScope::Canvas,
                handler,
                repeat: ActionRepeat::Ignore,
                defaults,
            })
            .expect("unique drawing action");
    }
}
