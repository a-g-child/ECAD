//! Opaque, typed identities with canonical text representations.

use std::{error::Error, fmt, str::FromStr};

/// An ID was zero or was not exactly 32 lowercase hexadecimal digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdError;

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("identity must be a nonzero 128-bit value encoded as 32 lowercase hex digits")
    }
}

impl Error for IdError {}

macro_rules! identity {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u128);

        impl $name {
            /// Wrap a nonzero identity supplied by the caller.
            ///
            /// Callers are responsible for uniqueness; this does not generate IDs.
            /// # Errors
            /// Returns [`IdError`] for zero.
            pub fn new(value: u128) -> Result<Self, IdError> {
                if value == 0 {
                    Err(IdError)
                } else {
                    Ok(Self(value))
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{:032x}", self.0)
            }
        }

        impl FromStr for $name {
            type Err = IdError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                if value.len() != 32
                    || !value
                        .bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                {
                    return Err(IdError);
                }
                Self::new(u128::from_str_radix(value, 16).map_err(|_| IdError)?)
            }
        }
    };
}

identity!(
    ProjectId,
    "Persistent identity of one project lineage, independent of its file path."
);
identity!(
    DeviceId,
    "Identity of one device occurrence; independent of its designation."
);
identity!(
    TerminalId,
    "Project-wide identity of a device terminal; independent of its number."
);
identity!(
    ConductorId,
    "Identity of an individual conductor; independent of its drawing."
);
identity!(
    SubsystemId,
    "Identity of a placed subsystem occurrence, never a reusable definition ID."
);
identity!(
    InterfacePortId,
    "Identity of one subsystem interface exposure of an existing terminal."
);
identity!(
    ConnectorId,
    "Device-local identity of one named physical connector group."
);
identity!(
    CableId,
    "Identity of a cable assembly grouping existing conductors."
);
identity!(
    DefinitionId,
    "Lineage identity of a reusable subsystem definition."
);
identity!(
    DefinitionRevisionId,
    "Identity of one immutable reusable subsystem revision."
);

identity!(
    ViewId,
    "Identity of a drawing view, separate from functional containment."
);
identity!(
    LabelId,
    "Identity of a free-standing drawing text annotation."
);
identity!(
    PolylineId,
    "Identity of a graphical polyline without electrical connectivity."
);
identity!(StyleId, "Identity of a project-owned named drawing style.");

identity!(
    AnchorId,
    "Identity of one placed terminal anchor in a drawing view."
);
identity!(
    RouteId,
    "Identity of one whole conductor route in a drawing view."
);

identity!(
    ProfileId,
    "Identity of a reusable personal/company profile outside project history."
);

identity!(
    SheetId,
    "Identity of a paper-space drawing sheet, separate from numbering and views."
);

identity!(
    DrawingDocumentId,
    "Identity of a logical drawing package, not an application session."
);

identity!(
    TemplateDefinitionId,
    "Lineage identity of a reusable sheet-template definition."
);
identity!(
    TemplateRevisionId,
    "Identity of an immutable saved sheet-template revision."
);
identity!(
    TemplateVariantId,
    "Identity of a paper/layout variant within a template definition."
);
identity!(
    TemplateTableId,
    "Identity of a retained title-block table within a template layout."
);
identity!(
    TemplateCellId,
    "Identity of a template cell, independent of its field or position."
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identities_have_one_canonical_nonzero_encoding() {
        let id = DeviceId::new(0xabcdef).unwrap();
        assert_eq!(id.to_string(), "00000000000000000000000000abcdef");
        assert_eq!(id.to_string().parse(), Ok(id));
        for invalid in [
            "1",
            "00000000000000000000000000000000",
            "00000000000000000000000000ABCDEF",
        ] {
            assert_eq!(invalid.parse::<DeviceId>(), Err(IdError));
        }
    }
}

identity!(
    TemplateGraphicId,
    "Identity of a retained template artwork object."
);

identity!(
    PictureId,
    "Stable identity of a graphical picture placement."
);

identity!(
    SymbolDefinitionId,
    "Lineage identity of a reusable schematic symbol."
);
identity!(
    SymbolRevisionId,
    "Identity of one complete immutable schematic symbol revision."
);
identity!(
    SymbolPinId,
    "Definition-local symbol connection pin, independent of real terminal IDs."
);
identity!(
    SymbolRepresentationId,
    "Identity of one view-local representation of an electrical device."
);

identity!(
    SymbolCategoryId,
    "Stable symbol-library category identity, independent of filesystem paths."
);

identity!(
    SymbolArtworkId,
    "Stable definition-local graphical artwork identity."
);

identity!(
    TemplateFieldId,
    "Stable semantic sheet-entry identity within a template definition."
);

identity!(
    InternalLinkId,
    "Device-local identity of a fixed internal conductive link."
);

identity!(
    TerminalBridgeId,
    "Identity of one installed terminal bridge occurrence."
);

identity!(NetId, "Identity of a project-wide named logical net.");

identity!(PairId, "Cable-local unordered core pair identity.");
identity!(ShieldId, "Cable-local continuous screen identity.");
identity!(ScreenBondId, "Cable-local screen-port bond identity.");

identity!(ConnectorProfileId, "Connector profile lineage identity.");
identity!(
    ConnectorProfileRevisionId,
    "Immutable connector profile body identity."
);
identity!(
    ContactId,
    "Profile-local contact identity, independent of printed identifier."
);
identity!(
    ConnectionLabelId,
    "Project-owned live connection label identity."
);

identity!(
    ManufacturerPartId,
    "Stable manufacturer-part lineage identity."
);
identity!(
    ManufacturerPartRevisionId,
    "Immutable declared manufacturer-part revision."
);
identity!(
    PartTerminalId,
    "Part-local terminal identity, independent of device terminals and drawing contacts."
);

identity!(
    PartCoreId,
    "Part-local cable core identity, independent of real conductor IDs."
);

identity!(
    CableDefinitionId,
    "Lineage identity of a reusable generic cable type."
);
identity!(
    CableRevisionId,
    "Identity of an immutable generic cable type revision."
);
identity!(
    CableCategoryId,
    "Stable user cable-category identity, independent of filesystem paths."
);

identity!(
    ManufacturerConnectionId,
    "Stable catalogue connection-reference identity, independent of checked terminals and real wiring."
);
