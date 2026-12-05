//! Informational library fields and validated reference pictures, separate from electrical source DTOs.
use crate::BridgeError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReferencePictureRow {
    data: String,
    mime: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DetailsRow {
    pub series: String,
    pub picture: Option<ReferencePictureRow>,
    #[serde(default)]
    pub record: crate::manufacturer_catalogue_rows::RecordRow,
}
impl From<&ManufacturerLibraryDetails> for DetailsRow {
    fn from(d: &ManufacturerLibraryDetails) -> Self {
        Self {
            series: d.series.clone(),
            record: (&d.record).into(),
            picture: d.picture.as_ref().map(|p| ReferencePictureRow {
                data: ecad_adapters::picture_base64(p),
                mime: p.format().mime().into(),
            }),
        }
    }
}
impl DetailsRow {
    pub fn parse(self) -> Result<ManufacturerLibraryDetails, BridgeError> {
        let picture = self
            .picture
            .map(|p| {
                let asset = ecad_adapters::picture_from_base64(&p.data).map_err(|_| {
                    BridgeError::new(
                        "manufacturer_library",
                        "Choose a valid PNG or JPEG reference picture up to 4 MiB and 4 megapixels",
                    )
                })?;
                if p.mime != asset.format().mime() {
                    return Err(BridgeError::new(
                        "manufacturer_library",
                        "The reference picture format does not match its content",
                    ));
                }
                Ok(asset)
            })
            .transpose()?;
        let details = ManufacturerLibraryDetails {
            series: self.series,
            record: self.record.parse()?,
            picture,
        };
        details
            .validate()
            .map_err(|e| BridgeError::new("manufacturer_library", e))?;
        Ok(details)
    }
}
