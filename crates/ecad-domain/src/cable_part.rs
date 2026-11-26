//! Immutable cable declarations; part-local cores never stand in for real project conductors.
use crate::*;
use std::collections::BTreeSet;
/// One declared physical core, independent of project conductor IDs and printed core marks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePartCore {
    /// Stable part-local core identity.
    pub id: PartCoreId,
    /// Manufacturer core reference; not an assertion about project physical marks or colours.
    pub designation: String,
    /// Explicit supported electrical roles, at least one required.
    pub roles: BTreeSet<TerminalRole>,
    /// Positive declared voltage capacity in millivolts; absent means unknown.
    pub max_voltage_mv: Option<u64>,
    /// Positive declared current capacity in milliamperes; absent means unknown.
    pub max_current_ma: Option<u64>,
    /// Exact declared nominal area; absent means unknown.
    pub nominal_area: Option<NominalArea>,
}
/// Complete declared pair and continuous-screen coverage. No bonds are inferred.
/// Screen coverage preserves multiplicity, including separate identical-coverage layers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CablePartConstruction {
    /// Disjoint unordered pairs of part-local cores.
    pub pairs: Vec<[PartCoreId; 2]>,
    /// Nonempty screen coverage sets; overlapping/identical layers are permitted.
    pub screens: Vec<BTreeSet<PartCoreId>>,
}
/// Candidate cable declaration, frozen by the validating constructor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePartContent {
    /// Exact immutable manufacturer lineage/revision, shared with the device catalogue namespace.
    pub reference: ManufacturerPartRef,
    /// Manufacturer name.
    pub manufacturer: String,
    /// Literal orderable code.
    pub order_code: String,
    /// Human description, at most 4000 characters.
    pub description: String,
    /// Required provenance/declaration source.
    pub source: String,
    /// Complete physical core inventory, including spares mapped to real free conductors.
    pub cores: Vec<CablePartCore>,
    /// Complete declared construction; None is unknown, Some(empty) declares ungrouped cores.
    pub construction: Option<CablePartConstruction>,
}
/// Immutable project-local cable declaration, distinct from device/connector parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CablePart {
    content: CablePartContent,
}
impl CablePart {
    /// Validate metadata, 1–256 cores, capacities and complete construction references.
    /// # Errors
    /// Duplicate IDs/designations, missing roles, zero capacities, invalid pairs/coverage reject.
    pub fn new(mut c: CablePartContent) -> Result<Self, ModelError> {
        for t in [&c.manufacturer, &c.order_code, &c.source] {
            crate::manufacturer_part::check_part_text(t)?;
        }
        if c.description.chars().count() > 4000 || c.cores.is_empty() || c.cores.len() > 256 {
            return Err(PartError::Invalid(
                "Cable declarations require 1–256 physical cores and a bounded description".into(),
            )
            .into());
        }
        let mut ids = BTreeSet::new();
        let mut names = BTreeSet::new();
        for core in &c.cores {
            crate::manufacturer_part::check_part_text(&core.designation)?;
            if !ids.insert(core.id)
                || !names.insert(core.designation.trim().to_owned())
                || core.roles.is_empty()
                || core.max_voltage_mv == Some(0)
                || core.max_current_ma == Some(0)
            {
                return Err(PartError::Invalid("Cable cores require unique identities/designations, explicit roles and positive capacities".into()).into());
            }
        }
        if let Some(construction) = &mut c.construction {
            if construction.screens.len() > 256 {
                return Err(
                    PartError::Invalid("Cable screen count exceeds its bound".into()).into(),
                );
            }
            let mut paired = BTreeSet::new();
            for pair in &mut construction.pairs {
                pair.sort();
                for core in pair {
                    if !ids.contains(core) || !paired.insert(*core) {
                        return Err(PartError::Invalid(
                            "Pair cores must exist and belong to exactly one declared pair".into(),
                        )
                        .into());
                    }
                }
            }
            for screen in &construction.screens {
                if screen.is_empty() || !screen.is_subset(&ids) {
                    return Err(PartError::Invalid(
                        "Screen coverage requires nonempty real part-core membership".into(),
                    )
                    .into());
                }
            }
            construction.pairs.sort();
            construction.screens.sort();
        }
        c.cores.sort_by_key(|core| core.id);
        Ok(Self { content: c })
    }
    /// Exact immutable offline body.
    pub fn content(&self) -> &CablePartContent {
        &self.content
    }
    /// Exact manufacturer revision identity.
    pub fn reference(&self) -> ManufacturerPartRef {
        self.content.reference
    }
}
