//! Validated physical conductor descriptions; independent of drawing styles and sizing analysis.
use crate::{CableId, ConductorId};
use std::{error::Error, fmt, num::NonZeroU64};

/// Invalid physical input or a cable-local marking conflict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConductorPhysicalError {
    /// Descriptions require 1–128 characters, no controls or surrounding whitespace.
    Text,
    /// Insulation has one to three distinct ordered literal descriptions.
    Colours,
    /// Area requires a positive exact value within the integer representation range.
    Area,
    /// Two target cable members have the same exact physical marking.
    DuplicateCoreMark {
        /// Cable containing the conflicting marks.
        cable: CableId,
        /// Earlier marked member.
        existing: ConductorId,
        /// Conflicting member.
        proposed: ConductorId,
    },
}
impl fmt::Display for ConductorPhysicalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text => write!(
                f,
                "Use 1–128 characters without control characters or surrounding whitespace"
            ),
            Self::Colours => write!(
                f,
                "Physical colour requires one to three distinct nonblank descriptions"
            ),
            Self::Area => write!(
                f,
                "Use a positive area in mm² with at most six decimal places, within the supported range; signs and exponents are not accepted"
            ),
            Self::DuplicateCoreMark {
                cable,
                existing,
                proposed,
            } => write!(
                f,
                "Core mark on conductor {proposed} conflicts with conductor {existing} in cable {cable}"
            ),
        }
    }
}
impl Error for ConductorPhysicalError {}

fn text(value: &str) -> Result<(), ConductorPhysicalError> {
    if value.is_empty()
        || value.chars().count() > 128
        || value.trim() != value
        || value.chars().any(char::is_control)
    {
        Err(ConductorPhysicalError::Text)
    } else {
        Ok(())
    }
}

/// Exact physical core marking, distinct from the project's wire number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreMark(String);
impl CoreMark {
    /// Validate bounded literal text without trimming or normalization.
    /// # Errors
    /// Rejects empty/oversized text, control characters or surrounding whitespace.
    pub fn new(value: String) -> Result<Self, ConductorPhysicalError> {
        text(&value)?;
        Ok(Self(value))
    }
    /// Exact preserved text; case and leading zeroes are meaningful.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One to three ordered literal insulation descriptions, with no inferred safety role or RGB value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicalColours(Vec<String>);
impl PhysicalColours {
    /// Validate a complete ordered list; absence is represented outside this type.
    /// # Errors
    /// Rejects empty/oversized lists, invalid descriptions or exact repeated components.
    pub fn new(values: Vec<String>) -> Result<Self, ConductorPhysicalError> {
        if !(1..=3).contains(&values.len()) {
            return Err(ConductorPhysicalError::Colours);
        }
        for (i, value) in values.iter().enumerate() {
            text(value)?;
            if values[..i].contains(value) {
                return Err(ConductorPhysicalError::Colours);
            }
        }
        Ok(Self(values))
    }
    /// Literal descriptions in entered order, independent of presentation palettes.
    pub fn descriptions(&self) -> &[String] {
        &self.0
    }
}

/// Positive nominal cross-sectional area in square micrometres, with exact decimal mm² conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NominalArea(NonZeroU64);
impl NominalArea {
    /// Construct from exact square micrometres; this bound does not assert engineering suitability.
    /// # Errors
    /// Rejects zero; every other u64 value is representable.
    pub fn new(square_micrometres: u64) -> Result<Self, ConductorPhysicalError> {
        NonZeroU64::new(square_micrometres)
            .map(Self)
            .ok_or(ConductorPhysicalError::Area)
    }
    /// Exact positive integer storage value; 1 mm² equals 1,000,000 µm².
    pub fn square_micrometres(self) -> u64 {
        self.0.get()
    }
    /// Parse decimal mm² using digits and an optional 1–6 digit fractional part, without rounding.
    /// # Errors
    /// Rejects signs, exponent/grouping syntax, zero, excessive precision and overflow.
    pub fn parse_mm2(value: &str) -> Result<Self, ConductorPhysicalError> {
        let bad = || ConductorPhysicalError::Area;
        let (whole, fraction) = value
            .split_once('.')
            .map_or((value, None), |(w, f)| (w, Some(f)));
        if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad());
        }
        let whole: u64 = whole.parse().map_err(|_| bad())?;
        let mut result = whole.checked_mul(1_000_000).ok_or_else(bad)?;
        if let Some(fraction) = fraction {
            if !(1..=6).contains(&fraction.len()) || !fraction.bytes().all(|b| b.is_ascii_digit()) {
                return Err(bad());
            }
            let mut amount: u64 = fraction.parse().map_err(|_| bad())?;
            for _ in fraction.len()..6 {
                amount *= 10;
            }
            result = result.checked_add(amount).ok_or_else(bad)?;
        }
        Self::new(result)
    }
    /// Canonical exact decimal mm² without redundant fractional zeroes.
    pub fn format_mm2(self) -> String {
        let value = self.0.get();
        let whole = value / 1_000_000;
        let fraction = value % 1_000_000;
        if fraction == 0 {
            whole.to_string()
        } else {
            let fraction = format!("{fraction:06}");
            format!("{whole}.{}", fraction.trim_end_matches('0'))
        }
    }
}

/// Optional source-owned conductor attributes; missing values remain unspecified.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConductorPhysical {
    /// Physical core marking, unique only within a containing cable.
    pub core_mark: Option<CoreMark>,
    /// Ordered literal insulation descriptions.
    pub colours: Option<PhysicalColours>,
    /// Nominal area; unrelated to graphical stroke width or schematic route length.
    pub nominal_area: Option<NominalArea>,
}
impl ConductorPhysical {
    /// Whether no engineering values have been specified.
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}
