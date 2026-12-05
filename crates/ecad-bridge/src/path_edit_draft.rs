//! One transport for wire and cable path geometry; physical identities stay separately typed.
use crate::{cable_path_draft::CablePathDraft, dto::*, route_segment_draft::RouteSegmentDraft};
use ecad_app::*;
use ecad_domain::ObjectRef;
pub(crate) enum PathEditDraft {
    Group(Box<crate::connection_group_draft::ConnectionGroupDraft>),
    Wire(Box<RouteSegmentDraft>),
    Cable(Box<CablePathDraft>),
}
impl PathEditDraft {
    pub fn begin(
        s: &Session,
        c: ActionContext,
        start: Option<[String; 2]>,
        reference: Option<String>,
        vertex: Option<usize>,
        tolerance: u32,
        serial: u64,
    ) -> Result<Self, BridgeError> {
        if !c.cable_segments.is_empty() {
            if vertex.is_some() {
                return Err(BridgeError::new(
                    "path",
                    "Span groups do not move bend handles",
                ));
            }
            return crate::connection_group_draft::ConnectionGroupDraft::begin(
                s, c, start, reference, tolerance, serial,
            )
            .map(|d| Self::Group(Box::new(d)));
        }
        if let Some(ObjectRef::Cable(id)) = c.selection.first() {
            if !c.route_segments.is_empty()
                || reference.as_ref().is_some_and(|r| r != &id.to_string())
            {
                return Err(BridgeError::new(
                    "cable_path",
                    "Keep the captured cable path or cancel before choosing another target",
                ));
            }
            Ok(Self::Cable(Box::new(CablePathDraft::begin(
                s, c, start, vertex, tolerance, serial,
            )?)))
        } else {
            Ok(Self::Wire(Box::new(RouteSegmentDraft::begin(
                s, c, start, reference, vertex, tolerance, serial,
            )?)))
        }
    }
    pub fn key(&self) -> String {
        match self {
            Self::Group(d) => d.key(),
            Self::Wire(d) => d.key(),
            Self::Cable(d) => d.key(),
        }
    }
    pub fn response(&self) -> Response {
        match self {
            Self::Group(d) => d.response(),
            Self::Wire(d) => d.response(),
            Self::Cable(d) => d.response(),
        }
    }
    pub fn choose(
        &mut self,
        s: &Session,
        id: &str,
        index: usize,
        vertex: bool,
    ) -> Result<Response, BridgeError> {
        match self {
            Self::Group(d) => d.choose(s, id, index, vertex),
            Self::Wire(d) => d.choose(s, id, index, vertex),
            Self::Cable(d) => d.choose(s, id, index, vertex),
        }
    }
    pub fn update(
        &mut self,
        s: &Session,
        id: &str,
        v: serde_json::Value,
    ) -> Result<Response, BridgeError> {
        match self {
            Self::Group(d) => d.update(s, id, v),
            Self::Wire(d) => d.update(s, id, v),
            Self::Cable(d) => d.update(s, id, v),
        }
    }
    pub fn take(&mut self, token: &str) -> Result<(ActionContext, ActionParameters), BridgeError> {
        match self {
            Self::Group(d) => d.take(token),
            Self::Cable(d) => d.take(token),
            Self::Wire(d) => d
                .take(token)
                .map(|(c, p)| (c, ActionParameters::RouteSegment(Box::new(p)))),
        }
    }
}
