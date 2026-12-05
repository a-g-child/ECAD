//! Human-readable drawing and electrical references for desktop feedback.
use crate::termination_rows::terminal_designation;
use ecad_domain::*;

pub(crate) fn caption(project: &Project, target: ObjectRef) -> String {
    let drawing = project.drawing();
    match target {
        ObjectRef::ObjectLabel(owner) => format!("{} label", caption(project, owner.target())),
        ObjectRef::Subsystem(id) => project
            .subsystem(id)
            .map(|s| s.name().into())
            .unwrap_or_else(|| "Subsystem".into()),
        ObjectRef::Device(id) => project
            .device(id)
            .map(|d| d.designation().into())
            .unwrap_or_else(|| "Device".into()),
        ObjectRef::Terminal(id) => {
            terminal_designation(project, id).unwrap_or_else(|| "Terminal".into())
        }
        ObjectRef::Anchor(id) => drawing
            .terminal_anchor(id)
            .map(|a| caption(project, ObjectRef::Terminal(a.terminal)))
            .unwrap_or_else(|| "Terminal".into()),
        ObjectRef::Symbol(id) => project
            .symbol_representation(id)
            .map(|s| caption(project, ObjectRef::Device(s.device)))
            .unwrap_or_else(|| "Symbol".into()),
        ObjectRef::CablePath { cable: id, .. } | ObjectRef::Cable(id) => project
            .cable(id)
            .map(|c| c.designation().into())
            .unwrap_or_else(|| "Cable".into()),
        ObjectRef::Conductor(id) => conductor(project, id),
        ObjectRef::Route(id) => drawing
            .route(id)
            .map(|route| conductor(project, route.conductor))
            .unwrap_or_else(|| "Wire path".into()),
        ObjectRef::View(id) => drawing
            .view(id)
            .map(|v| v.name.clone())
            .unwrap_or_else(|| "Drawing view".into()),
        ObjectRef::Port(id) => project
            .port(id)
            .map(|p| p.name().into())
            .unwrap_or_else(|| "Interface".into()),
        ObjectRef::Picture(_) => "Picture".into(),
        ObjectRef::Label(_) => "Text".into(),
        ObjectRef::Polyline(_) => "Artwork".into(),
    }
}

pub(crate) fn conductor(project: &Project, id: ConductorId) -> String {
    if let Some(number) = project.wire_number(id) {
        return format!("Wire {number}");
    }
    let Some(wire) = project.conductor(id) else {
        return "Wire".into();
    };
    if let Some(cable) = project.conductor_cable(id).and_then(|id| project.cable(id))
        && let Some(mark) = &wire.physical().core_mark
    {
        return format!("{} · core {}", cable.designation(), mark.as_str());
    }
    let [a, b] = [End::A, End::B].map(|end| {
        wire.endpoint(end)
            .map(|terminal| caption(project, ObjectRef::Terminal(terminal)))
            .unwrap_or_else(|| "Free end".into())
    });
    format!("{a} ↔ {b}")
}
