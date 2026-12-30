//! What an ability that is a replacement effect replaces.

use super::{Replaced, Replacement, Rewrite};

impl crate::Ability {
    /// Whether it replaces the move of the object it is on into a zone, from wherever it works
    /// ([`Replaced::ThisPutInto`], [`Replaced::ThisEntersUnpaid`]): a move reads it of the moving
    /// object.
    #[inline]
    pub const fn replaces_own_move(&self) -> bool {
        matches!(
            self.replacement(),
            Some(Replacement {
                replaces: Replaced::ThisPutInto(_) | Replaced::ThisEntersUnpaid,
                ..
            })
        )
    }

    /// Whether it replaces its object's entering unless mana was spent to cast it
    /// ([`Replaced::ThisEntersUnpaid`]), which asks what each spell was paid with.
    #[inline]
    pub const fn replaces_unpaid_entry(&self) -> bool {
        matches!(
            self.replacement(),
            Some(Replacement {
                replaces: Replaced::ThisEntersUnpaid,
                ..
            })
        )
    }

    /// Whether it replaces draws ([`Replaced::Draw`]). In its body, "that player"
    /// ([`crate::Players::ThatPlayer`]) is the player who would draw. An ability that only has a
    /// drawn card come from the bottom of the library ([`Rewrite::DrawFromBottom`]) replaces none.
    #[inline]
    pub const fn replaces_draws(&self) -> bool {
        matches!(
            self.replacement(),
            Some(Replacement {
                replaces: Replaced::Draw(..),
                ..
            })
        ) && !matches!(
            self.replacement(),
            Some(Replacement {
                rewrite: Rewrite::DrawFromBottom,
                ..
            })
        )
    }
}
