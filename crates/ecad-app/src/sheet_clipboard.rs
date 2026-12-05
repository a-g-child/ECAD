//! Session-local drawing clipboard and revision-bound, undoable paste proposals.
use crate::*;
use ecad_domain::*;
use std::collections::{BTreeMap, BTreeSet};

mod electrical;
mod graphics;
use electrical::CopiedElectrical;

pub(crate) struct SheetClipboard {
    pub(crate) input: InputId,
    source: Project,
    view: ViewId,
    objects: BTreeSet<ObjectRef>,
    pub(crate) pastes: i64,
}

/// A complete paste prepared for one destination revision and view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetPaste {
    pub(crate) copied_at: InputId,
    pub(crate) revision: Revision,
    pub(crate) view: ViewId,
    pub(crate) commands: Vec<Command>,
    pub(crate) selected: Vec<ObjectRef>,
}

pub(crate) fn copy_objects(
    p: &Project,
    view: ViewId,
    selection: &BTreeSet<ObjectRef>,
) -> Option<BTreeSet<ObjectRef>> {
    let mut objects = BTreeSet::new();
    for target in selection {
        let mut target = *target;
        if let ObjectRef::ObjectLabel(owner) = target {
            if p.object_label_base(owner).ok()?.0 != view {
                return None;
            }
            target = owner.target();
        }
        if let ObjectRef::Anchor(a) = target
            && let Some(s) = p.symbol_anchor_owner(a)
        {
            target = ObjectRef::Symbol(s);
        }
        let scope = match target {
            ObjectRef::Symbol(id) => p.symbol_representation(id)?.view,
            ObjectRef::Cable(id) => {
                let link = p.symbol_cable_link(view, id)?;
                objects.extend([ObjectRef::Symbol(link.a), ObjectRef::Symbol(link.b)]);
                link.view
            }
            ObjectRef::Route(id) => p.drawing().route(id)?.view,
            ObjectRef::Anchor(id) => p.drawing().terminal_anchor(id)?.view,
            ObjectRef::Picture(id) => p.drawing().picture(id)?.view,
            ObjectRef::Label(id) => p.drawing().label(id)?.view,
            ObjectRef::Polyline(id) => p.drawing().polyline(id)?.view,
            _ => return None,
        };
        if scope != view {
            return None;
        }
        objects.insert(target);
    }
    (!objects.is_empty()).then_some(objects)
}

impl SheetClipboard {
    pub(crate) fn capture(
        input: InputId,
        source: &Project,
        view: ViewId,
        objects: BTreeSet<ObjectRef>,
    ) -> Self {
        Self {
            input,
            source: source.clone(),
            view,
            objects,
            pastes: 0,
        }
    }
}

type PasteResult<T> = Result<T, Box<dyn std::error::Error>>;
type IdSource<'a> = &'a mut dyn FnMut() -> PasteResult<u128>;

impl Session {
    /// Prepare copies using fresh host-supplied identities, preserving captured values after later edits.
    /// # Errors
    /// Empty clipboards, allocation and coordinate failures produce no document edit.
    pub fn prepare_sheet_paste(&self, view: ViewId, ids: IdSource<'_>) -> PasteResult<SheetPaste> {
        let clip = self
            .clipboard
            .as_ref()
            .ok_or("Copy drawing objects first")?;
        let distance = clip
            .pastes
            .checked_add(1)
            .and_then(|n| n.checked_mul(5000))
            .ok_or(DrawingError::CoordinateOverflow)?;
        let delta = DrawingPoint {
            x: distance,
            y: distance,
        };
        let mut commands = graphics::missing_styles(clip, self.project());
        let mut selected = Vec::new();
        let electrical = CopiedElectrical::build(clip, self.project(), ids, &mut commands)?;
        graphics::append(
            clip,
            view,
            delta,
            &electrical,
            ids,
            &mut commands,
            &mut selected,
        )?;
        Ok(SheetPaste {
            copied_at: clip.input,
            revision: self.revision(),
            view,
            commands,
            selected,
        })
    }
}

/// Increment the trailing decimal suffix, preserving padding and arbitrary digit lengths.
fn allocate_name(source: &str, used: &mut BTreeSet<String>) -> String {
    let prefix = source.trim_end_matches(|c: char| c.is_ascii_digit());
    let mut digits = source.as_bytes()[prefix.len()..].to_vec();
    loop {
        let mut carry = true;
        for digit in digits.iter_mut().rev() {
            if *digit < b'9' {
                *digit += 1;
                carry = false;
                break;
            }
            *digit = b'0';
        }
        if carry {
            digits.insert(0, b'1');
        }
        let name = format!(
            "{prefix}{}",
            std::str::from_utf8(&digits).expect("decimal digits")
        );
        if used.insert(name.clone()) {
            return name;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbering_skips_collisions_and_preserves_padding_and_free_text_prefixes() {
        let mut used = ["-X009".into(), "-X010".into(), "Relay1".into()].into();
        assert_eq!(allocate_name("-X009", &mut used), "-X011");
        assert_eq!(allocate_name("-X009", &mut used), "-X012");
        assert_eq!(allocate_name("Relay", &mut used), "Relay2");
        assert_eq!(allocate_name("W999", &mut used), "W1000");
    }
}
