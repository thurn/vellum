//! Whether a continuous effect asks its controller something as it begins.

use super::{ChosenKind, Modification, Protection};

impl Modification {
    /// Whether one of `modifications` can ask a player to choose as its effect begins
    /// ([`Protection::ChosenColor`], [`Protection::ColorlessOrChosenColor`],
    /// [`Modification::Chosen`]), when a resolving spell or ability says it. The same words of a
    /// static ability read what its permanent chose as it entered.
    pub const fn any_asks(modifications: &[Modification]) -> bool {
        let mut i = 0;
        while i < modifications.len() {
            if let Modification::AddProtection(
                Protection::ChosenColor
                | Protection::ColorlessOrChosenColor
                | Protection::ArtifactOrChosenColor
                | Protection::From(crate::Filter::Chosen(ChosenKind::CardType)),
            )
            | Modification::SnowLandwalkOfChosenType
            | Modification::HexproofFromChosenColor
            | Modification::Chosen { .. } = modifications[i]
            {
                return true;
            }
            i += 1;
        }
        false
    }
}
