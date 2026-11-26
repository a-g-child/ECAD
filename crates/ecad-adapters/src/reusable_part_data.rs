//! Capability gates for part-bearing electrical bodies, independent of outer versions.
pub(crate) fn has_parts(p: &ecad_domain::Project) -> bool {
    p.manufacturer_parts().len() != 0
        || p.device_part_states().len() != 0
        || p.cable_parts().len() != 0
        || p.cable_part_states().len() != 0
}

pub(crate) fn definition_requires_parts(v: &serde_json::Value) -> bool {
    let body = &v["body"];
    body["schema_version"].as_u64().is_some_and(|v| v >= 9)
        || body.get("manufacturer_parts").is_some()
        || body.get("cable_parts").is_some()
}

pub(crate) fn project_requires_parts(v: &serde_json::Value) -> bool {
    v["definitions"]
        .as_array()
        .is_some_and(|rows| rows.iter().any(definition_requires_parts))
}
