//! Strict connector/group and cable depiction DTOs; source and occurrence IDs remain distinct.
use crate::ProjectFileError;
use ecad_domain::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConnectorData {
    id: String,
    name: String,
    contacts: Vec<ContactData>,
    unused: Vec<String>,
    standalone: bool,
    part: Option<[String; 2]>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ContactData {
    terminal: String,
    reference: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConnectorRefData {
    device: String,
    connector: String,
}
impl From<ConnectorRef> for ConnectorRefData {
    fn from(r: ConnectorRef) -> Self {
        Self {
            device: r.device.to_string(),
            connector: r.connector.to_string(),
        }
    }
}
impl ConnectorRefData {
    pub(crate) fn parse(self) -> Result<ConnectorRef, ProjectFileError> {
        Ok(ConnectorRef {
            device: self.device.parse()?,
            connector: self.connector.parse()?,
        })
    }
}
impl From<&Connector> for ConnectorData {
    fn from(c: &Connector) -> Self {
        Self {
            id: c.id.to_string(),
            name: c.name.clone(),
            contacts: c
                .contacts
                .iter()
                .map(|(t, r)| ContactData {
                    terminal: t.to_string(),
                    reference: r.clone(),
                })
                .collect(),
            unused: c.unused.iter().map(ToString::to_string).collect(),
            standalone: c.standalone,
            part: c
                .part
                .map(|p| [p.definition.to_string(), p.revision.to_string()]),
        }
    }
}
impl ConnectorData {
    pub(crate) fn parse(self) -> Result<Connector, ProjectFileError> {
        let mut contacts = BTreeMap::new();
        let mut unused = BTreeSet::new();
        for c in self.contacts {
            if contacts.insert(c.terminal.parse()?, c.reference).is_some() {
                return Err(
                    ModelError::from(ConnectorError("Duplicate connector contact".into())).into(),
                );
            }
        }
        for t in self.unused {
            if !unused.insert(t.parse()?) {
                return Err(ModelError::from(ConnectorError(
                    "Duplicate unused connector contact".into(),
                ))
                .into());
            }
        }
        Ok(Connector {
            id: self.id.parse()?,
            name: self.name,
            contacts,
            unused,
            standalone: self.standalone,
            part: self
                .part
                .map(|p| {
                    Ok::<_, ProjectFileError>(ManufacturerPartRef {
                        definition: p[0].parse()?,
                        revision: p[1].parse()?,
                    })
                })
                .transpose()?,
        })
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CableLinkData {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    overview: bool,
    cable: String,
    view: String,
    a: String,
    b: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "authored_points"
    )]
    points_um: Option<Vec<[i64; 2]>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    caption_offset_um: Option<[i64; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    appearance: Option<crate::schema_drawing_values::AppearanceData>,
}
fn authored_points<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<[i64; 2]>>, D::Error> {
    let points = Vec::<[i64; 2]>::deserialize(d)?;
    if !(2..=4096).contains(&points.len()) {
        return Err(serde::de::Error::custom(
            "An authored cable path needs 2–4096 vertices",
        ));
    }
    Ok(Some(points))
}
pub(crate) fn links(p: &Project) -> Vec<CableLinkData> {
    p.symbol_cable_links()
        .map(|l| CableLinkData {
            overview: l.overview,
            appearance: (l.appearance != Appearance::default()).then(|| (&l.appearance).into()),
            caption_offset_um: (l.label_offset != DrawingPoint::default())
                .then_some([l.label_offset.x, l.label_offset.y]),
            cable: l.cable.to_string(),
            view: l.view.to_string(),
            a: l.a.to_string(),
            b: l.b.to_string(),
            points_um: (!l.points.is_empty())
                .then(|| l.points.iter().map(|p| [p.x, p.y]).collect()),
        })
        .collect()
}
pub(crate) fn install_links(
    rows: Vec<CableLinkData>,
    p: &mut Project,
) -> Result<(), ProjectFileError> {
    let mut seen = BTreeSet::new();
    for r in rows {
        let link = SymbolCableLink {
            overview: r.overview,
            label_offset: r
                .caption_offset_um
                .map(|[x, y]| DrawingPoint { x, y })
                .unwrap_or_default(),
            appearance: r
                .appearance
                .map(TryInto::try_into)
                .transpose()?
                .unwrap_or_default(),
            points: r
                .points_um
                .unwrap_or_default()
                .into_iter()
                .map(|[x, y]| DrawingPoint { x, y })
                .collect(),
            cable: r.cable.parse()?,
            view: r.view.parse()?,
            a: r.a.parse()?,
            b: r.b.parse()?,
        };
        if !seen.insert((link.view, link.cable)) {
            return Err(
                ModelError::from(ConnectorError("Duplicate cable depiction".into())).into(),
            );
        }
        p.set_symbol_cable_link(link.view, link.cable, Some(link))?;
    }
    Ok(())
}
/// The feature requires an explicit project/body version; old field-free content stays canonical.
pub(crate) fn has_content(p: &Project) -> bool {
    p.devices().any(|d| d.connectors().len() > 0)
        || p.cables()
            .any(|c| [End::A, End::B].iter().any(|e| c.connector(*e).is_some()))
        || p.symbol_cable_links().len() > 0
        || p.symbol_revisions()
            .any(|b| b.connector_contacts().is_some())
        || p.symbol_representations().any(|r| r.connector.is_some())
        || p.device_part_states()
            .any(|(_, s)| s.assignment.as_ref().is_some_and(|a| a.selection_only))
}
/// Detect new fields before migrating old envelopes, including explicitly empty fields.
pub(crate) fn fields(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Object(m) => {
            let feature = (m.contains_key("designation")
                && m.contains_key("terminals")
                && m.contains_key("connectors"))
                || (m.contains_key("endpoints") && m.contains_key("connector_refs"))
                || (m.contains_key("reference")
                    && m.contains_key("artwork")
                    && m.contains_key("connector_contacts"))
                || (m.contains_key("symbol")
                    && m.contains_key("pins")
                    && m.contains_key("connector"))
                || (m.contains_key("kind") && m.contains_key("symbol_cables"))
                || (m.contains_key("mapping")
                    && m.contains_key("definition")
                    && m.contains_key("selection_only"));
            feature || m.values().any(fields)
        }
        serde_json::Value::Array(a) => a.iter().any(fields),
        _ => false,
    }
}
/// Outer project envelopes install MFP sources after electrical structure; retain port references explicitly.
pub(crate) fn defer_parts(
    devices: &mut [crate::schema::DeviceData],
) -> Result<Vec<(DeviceId, ConnectorId, ManufacturerPartRef)>, ProjectFileError> {
    let mut result = vec![];
    for d in devices {
        for c in &mut d.connectors {
            if let Some(p) = c.part.take() {
                result.push((
                    d.id.parse()?,
                    c.id.parse()?,
                    ManufacturerPartRef {
                        definition: p[0].parse()?,
                        revision: p[1].parse()?,
                    },
                ));
            }
        }
    }
    Ok(result)
}
pub(crate) fn install_parts(
    rows: Vec<(DeviceId, ConnectorId, ManufacturerPartRef)>,
    p: &mut Project,
) -> Result<(), ProjectFileError> {
    for (device, id, part) in rows {
        let groups = p
            .device(device)
            .ok_or(ModelError::MissingDevice(device))?
            .connectors()
            .cloned()
            .map(|mut c| {
                if c.id == id {
                    c.part = Some(part);
                }
                c
            })
            .collect();
        p.set_device_connectors(device, groups)?;
    }
    Ok(())
}
