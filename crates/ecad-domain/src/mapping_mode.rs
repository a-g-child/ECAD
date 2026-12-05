//! Saved reference mapping intent, distinct from its effective links.
/// Reference matching policy. Legacy maps retain explicit custom intent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MappingMode {
    /// An MFP choice for a collapsed connector, without detailed contact links.
    Selection,
    /// Unique exact reference matching, captured before committing.
    Automatic,
    /// Explicit connections, including legacy maps.
    #[default]
    Custom,
}
impl MappingMode {
    /// Stable transport/storage spelling.
    pub fn key(self) -> &'static str {
        match self {
            Self::Selection => "selection",
            Self::Automatic => "automatic",
            Self::Custom => "custom",
        }
    }
    /// Parse a mode without silently defaulting unknown values.
    /// # Errors
    /// Rejects unsupported policies.
    pub fn parse(value: &str) -> Result<Self, crate::ModelError> {
        match value {
            "selection" => Ok(Self::Selection),
            "automatic" => Ok(Self::Automatic),
            "custom" => Ok(Self::Custom),
            _ => Err(crate::PartError::Invalid("Choose Automatic or Custom mapping".into()).into()),
        }
    }
}
