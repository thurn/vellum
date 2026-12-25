//! Terms of a cast that let mana pay for other colors.

use super::CastTerms;

impl CastTerms {
    /// These terms, with "you may spend mana as though it were mana of any color to cast that
    /// spell".
    #[must_use]
    pub const fn any_color(self) -> CastTerms {
        CastTerms {
            any_color: true,
            ..self
        }
    }
}
