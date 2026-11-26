//! Continuous end-to-end merge, with explicit physical compatibility and exact undo.
use super::*;
pub(super) fn ends(
    original: &Project,
    project: &Project,
    source: &DrawingRoute,
    source_end: End,
    target: &DrawingRoute,
    target_end: End,
) -> Result<(Vec<Command>, RouteId, Vec<String>), WireJoinError> {
    let target_wire = project.conductor(target.conductor).expect("route wire");
    if target_wire.endpoint(target_end).is_some() || target.anchors[slot(target_end)].is_some() {
        return Err(WireJoinError::Invalid("Choose a floating wire end"));
    }
    let point = |r: &DrawingRoute, e: End| {
        if e == End::A {
            r.points[0]
        } else {
            *r.points.last().unwrap()
        }
    };
    if point(source, source_end) != point(target, target_end) {
        return Err(WireJoinError::Invalid("Route to the free wire end."));
    }
    let source_cable = project.conductor_cable(source.conductor);
    let target_cable = project.conductor_cable(target.conductor);
    if source_cable.is_some() && target_cable.is_some() {
        return Err(WireJoinError::Invalid(
            "Cable cores can’t be joined end to end while both are assigned to cables.",
        ));
    }
    let (kept, kept_end, removed, removed_end) =
        if target_cable.is_some() || original.conductor(source.conductor).is_none() {
            (target, target_end, source, source_end)
        } else {
            (source, source_end, target, target_end)
        };
    let keep = project.conductor(kept.conductor).unwrap();
    let other = project.conductor(removed.conductor).unwrap();
    let keep_number = project.wire_number(keep.id());
    let other_number = project.wire_number(other.id());
    if keep_number.is_some() && other_number.is_some() && keep_number != other_number {
        return Err(WireJoinError::Invalid(
            "These wires have different numbers. Match or clear them before joining.",
        ));
    }
    let mut commands = vec![
        Command::Route(RouteCommand::Remove(kept.id)),
        Command::Route(RouteCommand::Remove(removed.id)),
        Command::RemoveConductor(other.id()),
        Command::SetTermination {
            conductor: keep.id(),
            end: kept_end,
            terminal: other.endpoint(opposite(removed_end)),
        },
    ];
    commands.extend(physical_commands(project, keep, other)?);
    if keep_number.is_none()
        && let Some(number) = other_number
    {
        commands.push(Command::ReplaceWireNumbers(
            [(keep.id(), Some(number.to_owned()))].into(),
        ));
    }
    let mut points = kept.points.clone();
    if kept_end == End::A {
        points.reverse();
    }
    let mut tail = removed.points.clone();
    if removed_end == End::B {
        tail.reverse();
    }
    points.extend(tail.into_iter().skip(1));
    if kept_end == End::A {
        points.reverse();
    }
    let mut merged = kept.clone();
    merged.points = points;
    if kept.mode == RouteMode::Free || removed.mode == RouteMode::Free {
        merged.mode = RouteMode::Free;
    }
    merged.anchors[slot(kept_end)] = removed.anchors[slot(opposite(removed_end))];
    commands.push(Command::Route(RouteCommand::Insert(merged.simplified())));
    let mut notices=vec!["Join into one continuous wire. Compatible physical values are combined; the retained wire keeps its identity and appearance.".into()];
    if let Some(number) = keep_number.or(other_number) {
        notices.push(format!("Keep wire number {number}."));
    }
    if let Some(cable) = project
        .conductor_cable(keep.id())
        .and_then(|id| project.cable(id))
    {
        notices.push(format!(
            "Keep the allocated core in cable ‘{}’, its marking, construction and part mapping.",
            cable.designation()
        ));
    }
    Ok((commands, kept.id, notices))
}

fn physical_commands(
    project: &Project,
    keep: &Conductor,
    other: &Conductor,
) -> Result<Vec<Command>, WireJoinError> {
    let mut commands = Vec::new();
    for (field, empty, other_empty, equal) in [
        (
            PropertyId::CoreMark,
            keep.physical().core_mark.is_none(),
            other.physical().core_mark.is_none(),
            keep.physical().core_mark == other.physical().core_mark,
        ),
        (
            PropertyId::PhysicalColours,
            keep.physical().colours.is_none(),
            other.physical().colours.is_none(),
            keep.physical().colours == other.physical().colours,
        ),
        (
            PropertyId::NominalArea,
            keep.physical().nominal_area.is_none(),
            other.physical().nominal_area.is_none(),
            keep.physical().nominal_area == other.physical().nominal_area,
        ),
    ] {
        if !empty && !other_empty && !equal {
            return Err(WireJoinError::Invalid(
                "Match the wire properties before joining. Check the core mark, insulation and conductor area.",
            ));
        }
        if empty && !other_empty {
            commands.push(Command::SetProperty {
                target: ObjectRef::Conductor(keep.id()),
                property: field,
                value: project
                    .property(ObjectRef::Conductor(other.id()), field)?
                    .value,
            });
        }
    }
    Ok(commands)
}
