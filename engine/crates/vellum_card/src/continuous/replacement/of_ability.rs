//! What an ability that is a replacement effect replaces.

use super::{Replaced, Replacement};

impl crate::Ability {
    /// Whether it replaces the move of the object it is on into a zone, from wherever it works
    /// ([`Replaced::ThisPutInto`]): a move reads it of the moving object in any zone.
    #[inline]
    pub const fn replaces_own_move(&self) -> bool {
        matches!(
            self.replacement(),
            Some(Replacement {
                replaces: Replaced::ThisPutInto(_),
                ..
            })
        )
    }

    /// Whether it replaces draws ([`Replaced::Draw`]). In its body, "that player"
    /// ([`crate::Players::ThatPlayer`]) is the player who would draw.
    #[inline]
    pub const fn replaces_draws(&self) -> bool {
        matches!(
            self.replacement(),
            Some(Replacement {
                replaces: Replaced::Draw(..),
                ..
            })
        )
    }
}
