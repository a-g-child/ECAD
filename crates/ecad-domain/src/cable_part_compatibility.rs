//! Declared core role/rating/area and full pair/screen multiset comparison, without mutation.
use crate::*;
use std::collections::BTreeSet;
pub(crate) fn findings(
    p: &Project,
    cable: &Cable,
    state: &CablePartState,
    part: &CablePartContent,
    area_override: Option<(ConductorId, Option<NominalArea>)>,
) -> Vec<CablePartFinding> {
    use CablePartFindingCode::*;
    let assignment = state.assignment.as_ref().expect("selected part");
    let mut out = vec![];
    for core in &part.cores {
        let id = assignment.cores[&core.id];
        let need = state.requirements.get(&id).cloned().unwrap_or_default();
        let mut add = |code, incompatible| {
            out.push(CablePartFinding {
                code,
                conductor: Some(id),
                part_core: Some(core.id),
                incompatible,
            })
        };
        match need.role {
            None => add(RoleUnknown, false),
            Some(role) if !core.roles.contains(&role) => add(RoleMismatch, true),
            _ => {}
        }
        for (demand, capacity, unknown_need, unknown_cap, exceeded) in [
            (
                need.voltage_mv,
                core.max_voltage_mv,
                VoltageRequirementUnknown,
                VoltageCapacityUnknown,
                VoltageExceeded,
            ),
            (
                need.current_ma,
                core.max_current_ma,
                CurrentRequirementUnknown,
                CurrentCapacityUnknown,
                CurrentExceeded,
            ),
        ] {
            match (demand, capacity) {
                (None, _) => add(unknown_need, false),
                (Some(_), None) => add(unknown_cap, false),
                (Some(n), Some(cap)) if n > cap => add(exceeded, true),
                _ => {}
            }
        }
        let real_area = match area_override {
            Some((changed, area)) if changed == id => area,
            _ => {
                p.conductor(id)
                    .expect("validated member")
                    .physical()
                    .nominal_area
            }
        };
        match (real_area, core.nominal_area) {
            (None, _) => add(AreaRequirementUnknown, false),
            (Some(_), None) => add(AreaDeclarationUnknown, false),
            (Some(a), Some(b)) if a != b => add(AreaMismatch, true),
            _ => {}
        }
    }
    let mut add = |code, incompatible| {
        out.push(CablePartFinding {
            code,
            conductor: None,
            part_core: None,
            incompatible,
        })
    };
    if let Some(c) = &part.construction {
        let mut declared_pairs = c
            .pairs
            .iter()
            .map(|pair| {
                let mut ids = pair.map(|id| assignment.cores[&id]);
                ids.sort();
                ids
            })
            .collect::<Vec<_>>();
        declared_pairs.sort();
        let mut actual_pairs = cable
            .structure()
            .pairs()
            .map(CablePair::cores)
            .collect::<Vec<_>>();
        actual_pairs.sort();
        if declared_pairs != actual_pairs {
            add(PairMismatch, true);
        }
        let mut declared_screens = c
            .screens
            .iter()
            .map(|cores| {
                cores
                    .iter()
                    .map(|id| assignment.cores[id])
                    .collect::<BTreeSet<_>>()
            })
            .collect::<Vec<_>>();
        declared_screens.sort();
        let mut actual_screens = cable
            .structure()
            .shields()
            .map(|s| s.cores().collect::<BTreeSet<_>>())
            .collect::<Vec<_>>();
        actual_screens.sort();
        if declared_screens != actual_screens {
            add(ScreenMismatch, true);
        }
    } else {
        add(ConstructionUnknown, false);
    }
    out
}
