//! [`CastBudget`]: how much a free cast of several spells may take.

/// What [`crate::Effect::MayCastUpTo`] casts: "up to two instant and/or sorcery spells with
/// total mana value 6 or less". The spells are cast one after another as the effect resolves
/// (see CR 608.2g), and each one's mana value comes off what is left of the total before the
/// next is offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a separate clause a card may say"
)]
pub struct CastBudget {
    /// "Up to [spells] spells", or "any number of spells" ([`CastBudget::ANY_NUMBER`]).
    pub spells: u8,
    /// "With total mana value [N] or less", read of each spell as it would be on the stack, with
    /// X as 0 (see CR 107.3b). `None` where only the number of spells is limited.
    pub total_mana_value: Option<u8>,
    /// "With total mana value X or less", the X of the resolving spell or ability, in place of a
    /// number in [`CastBudget::total_mana_value`].
    pub within_x: bool,
    /// "Copy them. Cast the copies": each spell is a copy of its card, made as it is cast
    /// (see CR 707.12).
    pub copy: bool,
    /// "Cast the copies if able": the player can't decline while a spell can be cast, and
    /// picks only which is next. No other limit of the budget is then read.
    pub if_able: bool,
    /// A card stays on offer after a cast of it, until [`CastBudget::spells`] are cast: the
    /// copies of one card are cast one after another (see [`CastBudget::copies`]).
    pub again: bool,
}

impl CastBudget {
    /// The [`CastBudget::spells`] of a card that states no number of them.
    pub const ANY_NUMBER: u8 = u8::MAX;

    /// "Copy that card this many times. You may cast the copies": up to `count` copies of the one
    /// card offered, one after another as the effect resolves. A copy not cast ceases to exist
    /// (see CR 707.12).
    pub const fn copies(count: u8) -> CastBudget {
        CastBudget {
            spells: count,
            total_mana_value: None,
            within_x: false,
            copy: true,
            if_able: false,
            again: true,
        }
    }

    /// The casts to count on: [`CastBudget::spells`], or two where the card states no number, as
    /// of the two cards Spelltwine copies.
    pub const fn expected(self) -> u8 {
        if self.spells == Self::ANY_NUMBER {
            2
        } else {
            self.spells
        }
    }
}
