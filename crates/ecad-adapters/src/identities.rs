//! Fallible OS-random UUID-v4 generation outside the dependency-free domain.

use ecad_domain::{
    CableId, ConductorId, DefinitionId, DefinitionRevisionId, DeviceId, InterfacePortId, ProjectId,
    SubsystemId, TerminalId,
};

/// Generate typed persistent IDs from OS entropy, without timestamps or counters.
///
/// UUID-v4 collisions remain probabilistically possible; project insertion still
/// checks uniqueness. Fixed domain constructors remain available for imports/tests.
pub struct RandomIds;

impl RandomIds {
    /// Allocate a UUID value for a typed batch identity allocator.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn fresh_value() -> Result<u128, getrandom::Error> {
        random_value()
    }
    /// Allocate a stable device-local connector group identity.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn connector() -> Result<ecad_domain::ConnectorId, getrandom::Error> {
        Ok(ecad_domain::ConnectorId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Generate a reusable cable type identity using the operating system random source.
    pub fn cable_definition() -> Result<ecad_domain::CableDefinitionId, getrandom::Error> {
        Ok(ecad_domain::CableDefinitionId::new(random_value()?).expect("nonzero"))
    }
    /// Generate an immutable cable type revision identity.
    pub fn cable_revision() -> Result<ecad_domain::CableRevisionId, getrandom::Error> {
        Ok(ecad_domain::CableRevisionId::new(random_value()?).expect("nonzero"))
    }
    /// Generate a user cable category identity.
    pub fn cable_category() -> Result<ecad_domain::CableCategoryId, getrandom::Error> {
        Ok(ecad_domain::CableCategoryId::new(random_value()?).expect("nonzero"))
    }

    /// Allocate a fresh connector profile identity.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn connector_profile() -> Result<ecad_domain::ConnectorProfileId, getrandom::Error> {
        Ok(ecad_domain::ConnectorProfileId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Allocate a fresh connector profile revision identity.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn connector_profile_revision()
    -> Result<ecad_domain::ConnectorProfileRevisionId, getrandom::Error> {
        Ok(ecad_domain::ConnectorProfileRevisionId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Allocate a fresh contact identity.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn contact() -> Result<ecad_domain::ContactId, getrandom::Error> {
        Ok(ecad_domain::ContactId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Allocate a fresh connection label identity.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn connection_label() -> Result<ecad_domain::ConnectionLabelId, getrandom::Error> {
        Ok(ecad_domain::ConnectionLabelId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Allocate a cable-local pair identity.
    /// # Errors
    /// Propagates OS entropy failure.
    pub fn pair() -> Result<ecad_domain::PairId, getrandom::Error> {
        Ok(ecad_domain::PairId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a cable-local screen identity.
    /// # Errors
    /// Propagates OS entropy failure.
    pub fn shield() -> Result<ecad_domain::ShieldId, getrandom::Error> {
        Ok(ecad_domain::ShieldId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a cable-local screen bond identity.
    /// # Errors
    /// Propagates OS entropy failure.
    pub fn screen_bond() -> Result<ecad_domain::ScreenBondId, getrandom::Error> {
        Ok(ecad_domain::ScreenBondId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Allocate a fresh installed terminal bridge identity.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn terminal_bridge() -> Result<ecad_domain::TerminalBridgeId, getrandom::Error> {
        Ok(ecad_domain::TerminalBridgeId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a device-local fixed conductive link identity.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn internal_link() -> Result<ecad_domain::InternalLinkId, getrandom::Error> {
        Ok(ecad_domain::InternalLinkId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a stable symbol-library category identity.
    /// # Errors
    /// Propagates operating-system entropy failure.
    pub fn symbol_category() -> Result<ecad_domain::SymbolCategoryId, getrandom::Error> {
        Ok(ecad_domain::SymbolCategoryId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a reusable schematic symbol lineage.
    /// # Errors
    /// Propagates OS entropy failures without a weak fallback.
    pub fn symbol_definition() -> Result<ecad_domain::SymbolDefinitionId, getrandom::Error> {
        Ok(ecad_domain::SymbolDefinitionId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a complete immutable symbol revision.
    /// # Errors
    /// Propagates OS entropy failures without a weak fallback.
    pub fn symbol_revision() -> Result<ecad_domain::SymbolRevisionId, getrandom::Error> {
        Ok(ecad_domain::SymbolRevisionId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a stable definition-local symbol pin identity.
    /// # Errors
    /// Propagates OS entropy failures without a weak fallback.
    pub fn symbol_artwork() -> Result<ecad_domain::SymbolArtworkId, getrandom::Error> {
        Ok(ecad_domain::SymbolArtworkId::new(random_value()?).expect("nonzero random identity"))
    }
    /// Allocate a stable local pin identity.
    /// # Errors
    /// Propagates OS entropy failures.
    pub fn symbol_pin() -> Result<ecad_domain::SymbolPinId, getrandom::Error> {
        Ok(ecad_domain::SymbolPinId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a view-local symbol representation identity.
    /// # Errors
    /// Propagates OS entropy failures without a weak fallback.
    pub fn symbol_representation() -> Result<ecad_domain::SymbolRepresentationId, getrandom::Error>
    {
        Ok(ecad_domain::SymbolRepresentationId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Allocate a fresh picture placement identity.
    /// # Errors
    /// Propagates operating-system entropy failures.
    pub fn picture() -> Result<ecad_domain::PictureId, getrandom::Error> {
        let id = Self::label()?;
        Ok(id
            .to_string()
            .parse()
            .expect("same identity representation"))
    }
    /// Generate a stable title-block cell identity from OS entropy.
    /// # Errors
    /// Returns the original OS entropy failure without a weak fallback.
    pub fn template_cell() -> Result<ecad_domain::TemplateCellId, getrandom::Error> {
        Ok(ecad_domain::TemplateCellId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Generate a reusable template lineage from OS entropy.
    /// # Errors
    /// Returns the original OS entropy failure without a weak fallback.
    pub fn template_definition() -> Result<ecad_domain::TemplateDefinitionId, getrandom::Error> {
        Ok(ecad_domain::TemplateDefinitionId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Generate a fresh immutable template revision from OS entropy.
    /// # Errors
    /// Returns the original OS entropy failure without a weak fallback.
    pub fn template_revision() -> Result<ecad_domain::TemplateRevisionId, getrandom::Error> {
        Ok(ecad_domain::TemplateRevisionId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Generate a stable template variant identity from OS entropy.
    /// # Errors
    /// Returns the original OS entropy failure without a weak fallback.
    pub fn template_variant() -> Result<ecad_domain::TemplateVariantId, getrandom::Error> {
        Ok(ecad_domain::TemplateVariantId::new(random_value()?).expect("nonzero UUID"))
    }

    /// Generate a persistent logical drawing-package identity.
    /// # Errors
    /// Returns OS entropy failure without a weak fallback.
    pub fn drawing_document() -> Result<ecad_domain::DrawingDocumentId, getrandom::Error> {
        Ok(ecad_domain::DrawingDocumentId::new(random_value()?)
            .expect("UUID-v4 identity is nonzero"))
    }

    /// Generate a project-wide named net identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn net() -> Result<ecad_domain::NetId, getrandom::Error> {
        Ok(ecad_domain::NetId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }

    /// Generate a persistent sheet identity independently of its drawing number.
    /// # Errors
    /// Returns the OS entropy error without a weak fallback.
    pub fn sheet() -> Result<ecad_domain::SheetId, getrandom::Error> {
        Ok(ecad_domain::SheetId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a personal/company profile identity.
    /// # Errors
    /// Returns the OS entropy error without a weak fallback.
    pub fn profile() -> Result<ecad_domain::ProfileId, getrandom::Error> {
        Ok(ecad_domain::ProfileId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a placed terminal-anchor identity.
    /// # Errors
    /// Returns the OS entropy error without weak fallback.
    pub fn anchor() -> Result<ecad_domain::AnchorId, getrandom::Error> {
        Ok(ecad_domain::AnchorId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a whole-route identity.
    /// # Errors
    /// Returns the OS entropy error without weak fallback.
    pub fn route() -> Result<ecad_domain::RouteId, getrandom::Error> {
        Ok(ecad_domain::RouteId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }

    /// Generate a drawing view identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn view() -> Result<ecad_domain::ViewId, getrandom::Error> {
        Ok(ecad_domain::ViewId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a drawing annotation identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn label() -> Result<ecad_domain::LabelId, getrandom::Error> {
        Ok(ecad_domain::LabelId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a graphical path identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn polyline() -> Result<ecad_domain::PolylineId, getrandom::Error> {
        Ok(ecad_domain::PolylineId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a named drawing style identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn style() -> Result<ecad_domain::StyleId, getrandom::Error> {
        Ok(ecad_domain::StyleId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }

    /// Generate a reusable definition lineage identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn definition() -> Result<DefinitionId, getrandom::Error> {
        Ok(DefinitionId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate an immutable definition snapshot identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn definition_revision() -> Result<DefinitionRevisionId, getrandom::Error> {
        Ok(DefinitionRevisionId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a placed subsystem occurrence ID, not a reusable definition ID.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn subsystem() -> Result<SubsystemId, getrandom::Error> {
        Ok(SubsystemId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate an external interface identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn interface_port() -> Result<InterfacePortId, getrandom::Error> {
        Ok(InterfacePortId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a cable assembly identity.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn cable() -> Result<CableId, getrandom::Error> {
        Ok(CableId::new(random_value()?).expect("UUID-v4 identity is nonzero"))
    }
    /// Generate a project lineage ID.
    /// # Errors
    /// Returns the OS entropy error; no fallback to a weak or fixed source is used.
    pub fn project() -> Result<ProjectId, getrandom::Error> {
        Ok(ProjectId::new(random_value()?)
            .expect("UUID-v4 version bits guarantee a nonzero identity"))
    }

    /// Generate a device occurrence ID.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn device() -> Result<DeviceId, getrandom::Error> {
        Ok(DeviceId::new(random_value()?)
            .expect("UUID-v4 version bits guarantee a nonzero identity"))
    }

    /// Generate a terminal ID.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn terminal() -> Result<TerminalId, getrandom::Error> {
        Ok(TerminalId::new(random_value()?)
            .expect("UUID-v4 version bits guarantee a nonzero identity"))
    }

    /// Generate a conductor ID.
    /// # Errors
    /// Returns the OS entropy error.
    pub fn conductor() -> Result<ConductorId, getrandom::Error> {
        Ok(ConductorId::new(random_value()?)
            .expect("UUID-v4 version bits guarantee a nonzero identity"))
    }
}

fn random_value() -> Result<u128, getrandom::Error> {
    value_with(getrandom::fill)
}

fn value_with(
    fill: impl FnOnce(&mut [u8]) -> Result<(), getrandom::Error>,
) -> Result<u128, getrandom::Error> {
    let mut bytes = [0; 16];
    fill(&mut bytes)?;
    Ok(uuid::Builder::from_random_bytes(bytes)
        .into_uuid()
        .as_u128())
}

impl RandomIds {
    /// Allocate a stable definition-local sheet field identity.
    pub fn template_field() -> Result<ecad_domain::TemplateFieldId, getrandom::Error> {
        Ok(ecad_domain::TemplateFieldId::new(random_value()?).expect("nonzero UUID"))
    }
}

impl RandomIds {
    /// Allocate an immutable manufacturer part lineage identity.
    /// # Errors
    /// Returns OS entropy failures.
    pub fn manufacturer_part() -> Result<ecad_domain::ManufacturerPartId, getrandom::Error> {
        Ok(ecad_domain::ManufacturerPartId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate an immutable manufacturer part revision identity.
    /// # Errors
    /// Returns OS entropy failures.
    pub fn manufacturer_part_revision()
    -> Result<ecad_domain::ManufacturerPartRevisionId, getrandom::Error> {
        Ok(ecad_domain::ManufacturerPartRevisionId::new(random_value()?).expect("nonzero UUID"))
    }
    /// Allocate a stable part-local terminal identity independently of real terminals.
    /// # Errors
    /// Returns OS entropy failures.
    pub fn part_terminal() -> Result<ecad_domain::PartTerminalId, getrandom::Error> {
        Ok(ecad_domain::PartTerminalId::new(random_value()?).expect("nonzero UUID"))
    }
}

impl RandomIds {
    /// Allocate a part-local cable core identity independently of real conductors.
    /// # Errors
    /// Returns OS entropy failures.
    pub fn part_core() -> Result<ecad_domain::PartCoreId, getrandom::Error> {
        Ok(ecad_domain::PartCoreId::new(random_value()?).expect("nonzero UUID"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatter_sets_version_and_variant_without_discarding_supplied_randomness() {
        let value = value_with(|bytes| {
            bytes.fill(0xab);
            Ok(())
        })
        .unwrap();
        let id = uuid::Uuid::from_u128(value);
        assert_eq!(id.get_version_num(), 4);
        assert_eq!(id.get_variant(), uuid::Variant::RFC4122);
        assert_eq!(id.as_bytes()[0], 0xab);
        assert!(ProjectId::new(value).is_ok());
    }

    #[test]
    fn entropy_failure_is_returned_without_generating_an_identity() {
        assert_eq!(
            value_with(|_| Err(getrandom::Error::UNSUPPORTED)),
            Err(getrandom::Error::UNSUPPORTED)
        );
    }
}
