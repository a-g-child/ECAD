//! Library construction elements. Element IDs are scoped to the cable definition lineage.
use crate::CableLibraryError;
use std::collections::{BTreeMap, BTreeSet};

/// A physical element and its enclosure. A core slot connects the element to nominal conductor data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CableLayer {
    /// Stable element identity, also the default termination key for conductive elements.
    pub id: String,
    /// Enclosing element, or the cable itself.
    pub parent: Option<String>,
    /// Construction vocabulary validated at publication.
    pub kind: String,
    /// Editable human-readable label.
    pub name: String,
    /// One-based slot for conventional cores.
    pub slot: Option<u16>,
    /// Literal manufacturer and construction properties, including optional shared termination key.
    pub fields: BTreeMap<String, String>,
}

impl CableLayer {
    /// The cable-local electrical identity of a conductive element.
    pub fn termination(&self) -> Option<&str> {
        match self.kind.as_str() {
            "core" | "conductor" | "drain" => Some(&self.id),
            "screen" => Some(
                self.fields
                    .get("bond_to")
                    .map_or(self.id.as_str(), String::as_str),
            ),
            _ => None,
        }
    }
}

pub(crate) fn validate(layers: &[CableLayer], cores: u16) -> Result<(), CableLibraryError> {
    let bad = CableLibraryError::InvalidSpecification;
    if layers.is_empty() {
        return Ok(());
    }
    if layers.len() > 512 {
        return Err(bad("Use at most 512 construction elements"));
    }
    let by_id: BTreeMap<_, _> = layers.iter().map(|l| (l.id.as_str(), l)).collect();
    let mut slots = BTreeSet::new();
    if by_id.len() != layers.len() {
        return Err(bad("Construction identities must be unique"));
    }
    let mut pair_counts = BTreeMap::new();
    for l in layers {
        if l.id.is_empty()
            || l.id.len() > 80
            || !l.id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || l.name.trim().is_empty()
            || l.name.len() > 256
        {
            return Err(bad(
                "Each construction element needs a stable identity and a name",
            ));
        }
        if !matches!(
            l.kind.as_str(),
            "core"
                | "conductor"
                | "fibre"
                | "group"
                | "pair"
                | "screen"
                | "jacket"
                | "insulation"
                | "dielectric"
                | "drain"
                | "filler"
                | "separator"
                | "armour"
        ) {
            return Err(bad("Unknown cable construction element"));
        }
        match (l.kind.as_str(), l.slot) {
            ("core" | "conductor" | "fibre", Some(n))
                if (1..=cores).contains(&n) && slots.insert(n) => {}
            ("core" | "conductor" | "fibre", _) | (_, Some(_)) => {
                return Err(bad("Every core must occupy a distinct cable slot"));
            }
            _ => {}
        }
        let mut parent = l.parent.as_deref();
        let mut depth = 0;
        while let Some(id) = parent {
            let p = by_id
                .get(id)
                .ok_or(bad("Missing enclosing construction element"))?;
            if matches!(l.kind.as_str(), "core" | "conductor") && p.kind == "pair" {
                *pair_counts.entry(id).or_insert(0) += 1;
            }
            depth += 1;
            if depth > 32
                || matches!(
                    p.kind.as_str(),
                    "core" | "conductor" | "fibre" | "drain" | "filler"
                )
            {
                return Err(bad("Invalid enclosure or construction depth"));
            }
            parent = p.parent.as_deref();
        }
        if l.fields.len() > 48
            || l.fields
                .iter()
                .any(|(k, v)| k.is_empty() || k.len() > 64 || v.len() > 512)
        {
            return Err(bad("Construction property exceeds the supported limits"));
        }
        for (key, value) in &l.fields {
            if matches!(
                key.as_str(),
                "thickness_mm" | "diameter_mm" | "lay_mm" | "coverage"
            ) {
                let valid = value.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                    && value.parse::<f64>().is_ok_and(|v| {
                        v.is_finite() && v > 0.0 && (key != "coverage" || v <= 100.0)
                    });
                if !valid {
                    return Err(bad(
                        "Enter positive dimensions and screen coverage up to 100%",
                    ));
                }
            }
            if key == "strands" && value.parse::<u32>().map_or(true, |v| v == 0) {
                return Err(bad("Strand count must be a positive whole number"));
            }
        }
        if let Some(target) = l.fields.get("bond_to") {
            let other = by_id
                .get(target.as_str())
                .ok_or(bad("Missing screen bond target"))?;
            if l.kind != "screen"
                || other.id == l.id
                || !matches!(other.kind.as_str(), "screen" | "drain")
                || other.fields.contains_key("bond_to")
            {
                return Err(bad("Bond a screen to an independent screen or drain wire"));
            }
        }
    }
    if layers
        .iter()
        .any(|n| n.kind == "pair" && pair_counts.get(n.id.as_str()) != Some(&2))
    {
        return Err(bad("Each twisted pair must contain two conventional cores"));
    }
    if slots.len() != usize::from(cores) {
        return Err(bad("Construction must account for each cable core"));
    }
    Ok(())
}
