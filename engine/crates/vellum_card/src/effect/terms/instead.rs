//! The terms that say where a spell cast this way goes as it leaves the stack.

use super::CastTerms;
use crate::filter::Filter;

impl CastTerms {
    /// These terms, with "if that spell would be put into your graveyard, exile it instead".
    #[must_use]
    pub const fn exiled_instead(self) -> CastTerms {
        CastTerms {
            exiled_instead: true,
            ..self
        }
    }

    /// These terms, with "if a [`kind`] spell cast this way would be put into your graveyard,
    /// exile it instead".
    #[must_use]
    pub const fn exiled_instead_if(self, kind: &'static Filter) -> CastTerms {
        CastTerms {
            exiled_instead: true,
            exiled_if: Some(kind),
            ..self
        }
    }

    /// These terms, with "if that spell would be put into a graveyard, put it on the bottom of its
    /// owner's library instead".
    #[must_use]
    pub const fn bottomed_instead(self) -> CastTerms {
        CastTerms {
            bottomed_instead: true,
            ..self
        }
    }
}
