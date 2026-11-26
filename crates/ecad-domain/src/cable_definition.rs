//! Generic reusable cable intent; distinct from manufacturer parts and physical cable occurrences.
use crate::{CableDefinitionId, CableRevisionId, PictureAsset, PictureFormat};
use std::collections::BTreeSet;
/// Exact immutable cable type identity; IDs never imply chronological order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CableRef {
    /// Stable type lineage.
    pub definition: CableDefinitionId,
    /// Complete authored body.
    pub revision: CableRevisionId,
}
/// A user-named descriptive field; values are literal text, not electrical constraints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CableProperty {
    /// Nonblank, case-insensitively unique label within this type.
    pub label: String,
    /// Literal value, including user-authored units if useful.
    pub value: String,
}
/// User-defined section of literal cable properties, retained even when empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePropertyGroup {
    /// User-visible section name.
    pub name: String,
    /// Ordered fields within the section.
    pub properties: Vec<CableProperty>,
}
/// Portable reference photo; it has no drawing placement or machine-local path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePhoto {
    /// Fully decoded/validated PNG or JPEG content supplied by an adapter.
    pub asset: PictureAsset,
    /// Literal caption/alternative text.
    pub caption: String,
}
/// Editable cable-level description before immutable publication.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CableSpecification {
    /// Nonblank human-readable type name.
    pub name: String,
    /// Physical core count, including optical fibres; initial authoring supports 1–128.
    pub cores: u16,
    /// Ordered physical hierarchy, empty for legacy flat cable types.
    pub layers: Vec<crate::CableLayer>,
    /// Per-core physical descriptions indexed by one-based type slot.
    pub core_layout: std::collections::BTreeMap<u16, crate::ConductorPhysical>,
    /// Optional manufacturer description, not a checked manufacturer assignment.
    pub manufacturer: String,
    /// Optional printed/vendor part reference.
    pub part_number: String,
    /// Optional datasheet/provenance reference, never fetched automatically.
    pub reference: String,
    /// Up to 64 user-labelled descriptive properties.
    pub properties: Vec<CableProperty>,
    /// Built-in catalogue fields, identified by stable keys.
    pub attributes: std::collections::BTreeMap<String, String>,
    /// Ordered, user-named property sections.
    pub groups: Vec<CablePropertyGroup>,
    /// Up to four embedded reference photos.
    pub photos: Vec<CablePhoto>,
}
impl CableSpecification {
    /// Library slots that can become electrical conductors in a project cable, in slot order.
    pub fn electrical_slots(&self) -> impl Iterator<Item = u16> {
        let fibres: BTreeSet<_> = self
            .layers
            .iter()
            .filter(|layer| layer.kind == "fibre")
            .filter_map(|layer| layer.slot)
            .collect();
        (1..=self.cores).filter(move |slot| !fibres.contains(slot))
    }
}
/// Complete immutable reusable type; publishing never creates real project cores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CableRevision {
    reference: CableRef,
    specification: CableSpecification,
}
impl CableRevision {
    /// Validate a complete body before publication.
    /// # Errors
    /// Rejects invalid counts, excessive/blank text, duplicate labels and unsupported photo content.
    pub fn new(
        reference: CableRef,
        specification: CableSpecification,
    ) -> Result<Self, crate::CableLibraryError> {
        let bad = crate::CableLibraryError::InvalidSpecification;
        if specification.name.trim().is_empty()
            || specification.name.len() > 256
            || !(1..=128).contains(&specification.cores)
        {
            return Err(bad("Give the cable a name and 1–128 cores"));
        }
        if [
            &specification.manufacturer,
            &specification.part_number,
            &specification.reference,
        ]
        .iter()
        .any(|v| v.len() > 4096)
            || specification.properties.len() > 64
            || specification.photos.len() > 4
        {
            return Err(bad("Cable text, property or photo limits exceeded"));
        }
        crate::cable_layers::validate(&specification.layers, specification.cores)?;
        let mut marks = BTreeSet::new();
        for (slot, core) in &specification.core_layout {
            if !(1..=specification.cores).contains(slot) {
                return Err(bad("Core slot exceeds the cable core count"));
            }
            if core
                .core_mark
                .as_ref()
                .is_some_and(|m| !marks.insert(m.as_str()))
            {
                return Err(bad(
                    "Give each marked core a unique reference within its cable",
                ));
            }
        }
        let mut names = BTreeSet::new();
        if specification.groups.len() > 32
            || specification.groups.iter().any(|g| {
                g.name.trim().is_empty()
                    || g.name.len() > 128
                    || !names.insert(g.name.trim().to_lowercase())
            })
        {
            return Err(bad(
                "Use unique nonblank property category names (up to 32 categories)",
            ));
        }
        if specification
            .groups
            .iter()
            .map(|g| g.properties.len())
            .sum::<usize>()
            + specification.properties.len()
            > 64
        {
            return Err(bad("Use at most 64 custom properties per cable type"));
        }
        validate_attributes(&specification.attributes)?;
        for fields in std::iter::once(&specification.properties)
            .chain(specification.groups.iter().map(|g| &g.properties))
        {
            let mut labels = BTreeSet::new();
            for p in fields {
                if p.label.trim().is_empty()
                    || p.label.len() > 128
                    || p.value.len() > 4096
                    || !labels.insert(p.label.trim().to_lowercase())
                {
                    return Err(bad(
                        "Properties need unique nonblank labels (up to 128 characters)",
                    ));
                }
            }
        }
        if specification.photos.iter().any(|p| {
            p.caption.len() > 4096
                || !matches!(p.asset.format(), PictureFormat::Png | PictureFormat::Jpeg)
        }) {
            return Err(bad(
                "Use PNG/JPEG photos with captions up to 4096 characters",
            ));
        }
        Ok(Self {
            reference,
            specification,
        })
    }
    /// Exact published reference.
    pub fn reference(&self) -> CableRef {
        self.reference
    }
    /// Immutable cable-level values; photos share their validated bytes across clones.
    pub fn specification(&self) -> &CableSpecification {
        &self.specification
    }
}

/// Keep decimal datasheet values exact, including significant trailing zeroes.
fn validate_attributes(
    fields: &std::collections::BTreeMap<String, String>,
) -> Result<(), crate::CableLibraryError> {
    let bad = crate::CableLibraryError::InvalidSpecification;
    for (key, value) in fields {
        if value.trim().is_empty() || value.len() > 256 {
            return Err(bad("Invalid cable specification field"));
        }
        let message = match key.as_str() {
            "fire_rating" | "insulation" | "material" | "class" | "end_a" | "end_b" => continue,
            "area_mm2" => {
                crate::NominalArea::parse_mm2(value).map_err(|_| {
                    bad("Enter a positive area in mm² with up to six decimal places")
                })?;
                continue;
            }
            "outer_diameter_mm" => "Enter a positive outer diameter in mm",
            "installation_bend_radius_mm" => {
                "Enter a positive minimum installation bend radius in mm"
            }
            "flex_bend_radius_mm" => "Enter a positive minimum continuous-flex bend radius in mm",
            "impedance_ohm" => "Enter a positive characteristic impedance in ohms",
            "attenuation_frequency_mhz" => "Enter a positive attenuation frequency in MHz",
            "attenuation_db_per_100m" => "Enter a nonnegative attenuation in dB/100 m",
            _ => return Err(bad("Invalid cable specification field")),
        };
        let (whole, fraction) = value
            .split_once('.')
            .map_or((value.as_str(), None), |(w, f)| (w, Some(f)));
        if whole.is_empty()
            || !whole.bytes().all(|b| b.is_ascii_digit())
            || fraction.is_some_and(|f| f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()))
            || (key != "attenuation_db_per_100m"
                && !value.bytes().any(|b| matches!(b, b'1'..=b'9')))
        {
            return Err(bad(message));
        }
    }
    if fields.contains_key("attenuation_db_per_100m")
        != fields.contains_key("attenuation_frequency_mhz")
    {
        return Err(bad(
            "Enter both attenuation and its measurement frequency, or clear both fields",
        ));
    }
    Ok(())
}
