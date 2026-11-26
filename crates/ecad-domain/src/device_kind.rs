//! Source-owned physical connection classification, independent of symbol artwork.

/// Electrical device classification; it never implies links between different terminals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeviceKind {
    /// Generic equipment, including all legacy devices.
    #[default]
    Equipment,
    /// An intentionally modeled common connection.
    Junction,
    /// A physical splice with explicit real terminal connections.
    Splice,
}
impl DeviceKind {
    /// Stable engineering/report spelling, independent of a displayed designation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Equipment => "equipment",
            Self::Junction => "junction",
            Self::Splice => "splice",
        }
    }
}
