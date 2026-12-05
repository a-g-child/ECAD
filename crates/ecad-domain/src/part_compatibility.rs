//! Deterministic declared-data comparison; never infers function, demand or capacity from pin count.
use crate::*;
pub(crate) fn findings(
    r: &DevicePartRequirements,
    a: &PartAssignment,
    p: &ManufacturerPartContent,
) -> Vec<PartFinding> {
    use PartFindingCode::*;
    let mut result = vec![];
    let mut item = |code, incompatible| {
        result.push(PartFinding {
            code,
            terminal: None,
            part_terminal: None,
            incompatible,
        })
    };
    match r.kind {
        None => item(KindUnknown, false),
        Some(kind) if kind != p.kind => item(KindMismatch, true),
        _ => {}
    }
    if r.kind == Some(PartKind::Connector) || p.kind == PartKind::Connector || r.interface.is_some()
    {
        match (&r.interface, &p.interface) {
            (Some(x), Some(y)) if x != y => item(InterfaceMismatch, true),
            (Some(_), Some(_)) => {}
            _ => item(InterfaceUnknown, false),
        }
    }
    if a.selection_only {
        item(MappingUnknown, false);
        return result;
    }
    for terminal in &p.terminals {
        let Some(real) = a.terminals[&terminal.id] else {
            continue;
        };
        let required = r.terminals.get(&real).cloned().unwrap_or_default();
        let mut add = |code, incompatible| {
            result.push(PartFinding {
                code,
                terminal: Some(real),
                part_terminal: Some(terminal.id),
                incompatible,
            })
        };
        match required.role {
            None => add(RoleUnknown, false),
            Some(role) if !terminal.roles.contains(&role) => add(RoleMismatch, true),
            _ => {}
        }
        for (need, limit, unknown_need, unknown_limit, exceeded) in [
            (
                required.voltage_mv,
                terminal.max_voltage_mv,
                VoltageRequirementUnknown,
                VoltageCapacityUnknown,
                VoltageExceeded,
            ),
            (
                required.current_ma,
                terminal.max_current_ma,
                CurrentRequirementUnknown,
                CurrentCapacityUnknown,
                CurrentExceeded,
            ),
        ] {
            match (need, limit) {
                (None, _) => add(unknown_need, false),
                (Some(_), None) => add(unknown_limit, false),
                (Some(n), Some(cap)) if n > cap => add(exceeded, true),
                _ => {}
            }
        }
    }
    result
}
