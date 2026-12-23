//! Gloss type (`g_type` attribute: 4 codes observed). Stored as a
//! single variant — absent stays [`GlossType::Unspecified`] instead
//! of paying an `Option<String>` slot per gloss. Unknown codes at
//! pack time fail loudly. (`g_gend` is dropped from the schema: zero
//! occurrences in the data, no consumer.)

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum GlossType {
    Unspecified,
    Expl,
    Fig,
    Lit,
    Tm,
}

/// `from_index` order. Pinned by tests: appending is fine,
/// reordering is a format break.
pub const TABLE: [&str; 4] = ["expl", "fig", "lit", "tm"];

impl GlossType {
    /// Attribute code to variant (never `Unspecified` — absence maps
    /// there directly).
    pub fn from_entity(code: &str) -> Option<Self> {
        TABLE
            .iter()
            .position(|&e| e == code)
            .and_then(|i| u8::try_from(i).ok())
            .and_then(|i| Self::from_index(i + 1))
    }

    /// Discriminant to variant. Single place where table order meets
    /// discriminant order.
    pub fn from_index(i: u8) -> Option<Self> {
        Some(match i {
            0 => Self::Unspecified,
            1 => Self::Expl,
            2 => Self::Fig,
            3 => Self::Lit,
            4 => Self::Tm,
            _ => return None,
        })
    }

    /// Variant to code (`""` when unspecified).
    pub fn entity(self) -> &'static str {
        match self {
            Self::Unspecified => "",
            Self::Expl => TABLE[0],
            Self::Fig => TABLE[1],
            Self::Lit => TABLE[2],
            Self::Tm => TABLE[3],
        }
    }
}
