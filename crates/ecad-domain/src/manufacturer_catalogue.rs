//! Manufacturer catalogue identification and reference records; no topology or compatibility is inferred.
use crate::*;
use std::collections::BTreeSet;
/// A labelled datasheet or other information resource.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManufacturerResource {
    /// Human resource label.
    pub label: String,
    /// Web URL, file URI or relative resource reference; never fetched by the domain.
    pub location: String,
}
/// One supplier's independently authored ordering information.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManufacturerSupplier {
    /// Supplier name.
    pub name: String,
    /// Supplier-specific order number, preserving spelling and leading zeroes.
    pub part_number: String,
    /// Optional product reference.
    pub location: String,
    /// Optional purchasing/contact notes; no live availability or price is implied.
    pub details: String,
}
/// A stable catalogue connection reference, separate from checked part terminals and real wiring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManufacturerConnection {
    /// Stable reference identity within the catalogue part.
    pub id: ManufacturerConnectionId,
    /// Printed/reference connection name, for example 1 or A1.
    pub reference: String,
    /// Informational function note, for example 24V; never parsed as a rating.
    pub details: String,
}
/// Referenced representation/resource kind. A link never places or adopts content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManufacturerAssetKind {
    /// Reusable electrical symbol reference.
    Symbol,
    /// Two-dimensional CAD drawing reference.
    Drawing2d,
    /// Three-dimensional CAD model reference.
    Model3d,
}
/// One explicitly labelled symbol/drawing/model resource reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManufacturerAssetLink {
    /// Resource kind.
    pub kind: ManufacturerAssetKind,
    /// Human resource label.
    pub label: String,
    /// Exact reference or resource location, independent of part/order-code identity.
    pub location: String,
}
/// Exact default symbol recommendation; retaining a reference never imports or places it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManufacturerDefaultSymbol {
    /// Exact immutable symbol revision.
    pub symbol: SymbolRef,
    /// Last-known engineering name, retained when the source is unavailable.
    pub label: String,
}
/// Optional catalogue information, independent of checked electrical declarations and project state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManufacturerCatalogueRecord {
    /// Manufacturer model or family variant.
    pub model: String,
    /// Organisation-owned part number, independent of manufacturer/supplier numbers.
    pub internal_part_number: String,
    /// Organisation-owned descriptive information.
    pub internal_details: String,
    /// Explicit datasheet references.
    pub datasheets: Vec<ManufacturerResource>,
    /// Explicit supplier/order records.
    pub suppliers: Vec<ManufacturerSupplier>,
    /// None is unknown; Some(empty) explicitly records zero connections for any part class.
    pub connections: Option<Vec<ManufacturerConnection>>,
    /// Representation references, without imports, automatic matching or placement.
    pub links: Vec<ManufacturerAssetLink>,
    /// Optional exact default symbol, independent of existing sheet representations.
    pub default_symbol: Option<ManufacturerDefaultSymbol>,
}
impl ManufacturerCatalogueRecord {
    /// Validate bounded information and stable reference identities without electrical interpretation.
    /// # Errors
    /// Excessive/invalid text, unsupported URI schemes, duplicate identities and excessive rows reject.
    pub fn validate(&self) -> Result<(), ModelError> {
        if let Some(symbol) = &self.default_symbol {
            text("Default symbol label", &symbol.label, 2000, true)?;
        }
        text("Model", &self.model, 2000, false)?;
        text(
            "Internal part number",
            &self.internal_part_number,
            2000,
            false,
        )?;
        text("Internal details", &self.internal_details, 4000, false)?;
        if self.datasheets.len() > 32
            || self.suppliers.len() > 32
            || self.links.len() > 32
            || self.connections.as_ref().is_some_and(|c| c.len() > 256)
        {
            return Err(invalid(
                "Use at most 32 datasheets, suppliers and representation links, and 256 connection references",
            ));
        }
        for d in &self.datasheets {
            text("Datasheet label", &d.label, 2000, true)?;
            location(&d.location, true)?;
        }
        for s in &self.suppliers {
            text("Supplier name", &s.name, 2000, true)?;
            text("Supplier part number", &s.part_number, 2000, false)?;
            location(&s.location, false)?;
            text("Supplier details", &s.details, 4000, false)?;
        }
        let mut ids = BTreeSet::new();
        for c in self.connections.iter().flatten() {
            if !ids.insert(c.id) {
                return Err(invalid("Connection reference identities must be unique"));
            }
            text("Connection reference", &c.reference, 2000, true)?;
            text("Connection details", &c.details, 4000, false)?;
        }
        for l in &self.links {
            text("Representation label", &l.label, 2000, true)?;
            location(&l.location, true)?;
        }
        Ok(())
    }
}
fn invalid(message: &str) -> ModelError {
    PartError::Invalid(message.into()).into()
}
fn text(label: &str, value: &str, limit: usize, required: bool) -> Result<(), ModelError> {
    if (required && value.trim().is_empty())
        || value.chars().count() > limit
        || value
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(invalid(&format!(
            "{label} {}must contain at most {limit} characters",
            if required { "is required and " } else { "" }
        )));
    }
    Ok(())
}
fn location(value: &str, required: bool) -> Result<(), ModelError> {
    text("Resource reference", value, 2000, required)?;
    if value.chars().any(char::is_control) {
        return Err(invalid("Resource references must use a single line"));
    }
    if let Some((scheme, _)) = value.split_once(':') {
        // Drive-qualified paths are references too; they are never executed or opened here.
        if !(scheme.len() == 1 && scheme.as_bytes()[0].is_ascii_alphabetic())
            && !["http", "https", "file", "ecad-symbol"]
                .contains(&scheme.to_ascii_lowercase().as_str())
        {
            return Err(invalid(
                "Use a web/file reference, a relative path or an ecad-symbol reference",
            ));
        }
    }
    Ok(())
}
