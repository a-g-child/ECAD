//! Strict catalogue record values, distinct from electrical declarations and persisted envelopes.
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordRow {
    pub model: String,
    pub default_symbol: Option<DefaultSymbolRow>,
    pub internal_part_number: String,
    pub internal_details: String,
    pub datasheets: Vec<ResourceRow>,
    pub suppliers: Vec<SupplierRow>,
    pub connections: Option<Vec<ConnectionRow>>,
    pub links: Vec<AssetLinkRow>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DefaultSymbolRow {
    pub definition: String,
    pub revision: String,
    pub label: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ResourceRow {
    pub label: String,
    pub location: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SupplierRow {
    pub name: String,
    pub part_number: String,
    pub location: String,
    pub details: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConnectionRow {
    pub id: String,
    pub reference: String,
    pub details: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AssetLinkRow {
    pub kind: String,
    pub label: String,
    pub location: String,
}
impl From<&ManufacturerCatalogueRecord> for RecordRow {
    fn from(r: &ManufacturerCatalogueRecord) -> Self {
        Self {
            model: r.model.clone(),
            default_symbol: r.default_symbol.as_ref().map(|s| DefaultSymbolRow {
                definition: s.symbol.definition.to_string(),
                revision: s.symbol.revision.to_string(),
                label: s.label.clone(),
            }),
            internal_part_number: r.internal_part_number.clone(),
            internal_details: r.internal_details.clone(),
            datasheets: r
                .datasheets
                .iter()
                .map(|d| ResourceRow {
                    label: d.label.clone(),
                    location: d.location.clone(),
                })
                .collect(),
            suppliers: r
                .suppliers
                .iter()
                .map(|s| SupplierRow {
                    name: s.name.clone(),
                    part_number: s.part_number.clone(),
                    location: s.location.clone(),
                    details: s.details.clone(),
                })
                .collect(),
            connections: r.connections.as_ref().map(|cs| {
                cs.iter()
                    .map(|c| ConnectionRow {
                        id: c.id.to_string(),
                        reference: c.reference.clone(),
                        details: c.details.clone(),
                    })
                    .collect()
            }),
            links: r
                .links
                .iter()
                .map(|l| AssetLinkRow {
                    kind: match l.kind {
                        ManufacturerAssetKind::Symbol => "symbol",
                        ManufacturerAssetKind::Drawing2d => "drawing_2d",
                        ManufacturerAssetKind::Model3d => "model_3d",
                    }
                    .into(),
                    label: l.label.clone(),
                    location: l.location.clone(),
                })
                .collect(),
        }
    }
}
impl RecordRow {
    pub fn parse(self) -> Result<ManufacturerCatalogueRecord, crate::ManufacturerLibraryFileError> {
        let record = ManufacturerCatalogueRecord {
            model: self.model,
            internal_part_number: self.internal_part_number,
            internal_details: self.internal_details,
            default_symbol: self
                .default_symbol
                .map(DefaultSymbolRow::parse)
                .transpose()?,
            datasheets: self
                .datasheets
                .into_iter()
                .map(|d| ManufacturerResource {
                    label: d.label,
                    location: d.location,
                })
                .collect(),
            suppliers: self
                .suppliers
                .into_iter()
                .map(|s| ManufacturerSupplier {
                    name: s.name,
                    part_number: s.part_number,
                    location: s.location,
                    details: s.details,
                })
                .collect(),
            connections: self
                .connections
                .map(|rows| {
                    rows.into_iter()
                        .map(ConnectionRow::parse)
                        .collect::<Result<Vec<_>, crate::ManufacturerLibraryFileError>>()
                })
                .transpose()?,
            links: self
                .links
                .into_iter()
                .map(AssetLinkRow::parse)
                .collect::<Result<Vec<_>, crate::ManufacturerLibraryFileError>>()?,
        };
        record.validate().map_err(|e| invalid(&e.to_string()))?;
        Ok(record)
    }
}
impl DefaultSymbolRow {
    fn parse(self) -> Result<ManufacturerDefaultSymbol, crate::ManufacturerLibraryFileError> {
        Ok(ManufacturerDefaultSymbol {
            symbol: SymbolRef {
                definition: self
                    .definition
                    .parse()
                    .map_err(|_| invalid("Default symbol reference is invalid"))?,
                revision: self
                    .revision
                    .parse()
                    .map_err(|_| invalid("Default symbol revision is invalid"))?,
            },
            label: self.label,
        })
    }
}
impl ConnectionRow {
    fn parse(self) -> Result<ManufacturerConnection, crate::ManufacturerLibraryFileError> {
        Ok(ManufacturerConnection {
            id: self
                .id
                .parse()
                .map_err(|_| invalid("Connection reference identity is invalid"))?,
            reference: self.reference,
            details: self.details,
        })
    }
}
impl AssetLinkRow {
    fn parse(self) -> Result<ManufacturerAssetLink, crate::ManufacturerLibraryFileError> {
        let kind = match self.kind.as_str() {
            "symbol" => ManufacturerAssetKind::Symbol,
            "drawing_2d" => ManufacturerAssetKind::Drawing2d,
            "model_3d" => ManufacturerAssetKind::Model3d,
            _ => {
                return Err(invalid(
                    "Choose symbol, 2D drawing or 3D model for a representation link",
                ));
            }
        };
        Ok(ManufacturerAssetLink {
            kind,
            label: self.label,
            location: self.location,
        })
    }
}

fn invalid(message: &str) -> crate::ManufacturerLibraryFileError {
    crate::ManufacturerLibraryFileError::Invalid(message.into())
}
