//! Drawing authoring/delete registrations, preserving stable existing placement identities.
use crate::*;
pub(crate) fn register(registry: &mut ActionRegistry) {
    crate::symbol_library_actions::register(registry);
    crate::cable_library_actions::register(registry);
    crate::symbol_editor_actions::register(registry);
    for (id, label, description, handler) in [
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
            "Drag a wire segment perpendicular to its direction, adding local elbows while keeping pin connections fixed",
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
            "drawing.conductor.create",
            "Draw wire",
            "Draw wires freely, connect terminal pins, join floating ends or branch with junctions",
            ActionHandler::ConnectTerminals,
        ),
        (
            "drawing.selection.delete",
            "Delete drawing selection",
            "Remove selected drawing items; selected path sections require a reviewed electrical cut",
            ActionHandler::DeleteDrawing,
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
