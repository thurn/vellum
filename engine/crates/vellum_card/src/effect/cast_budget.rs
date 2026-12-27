//! [`CastBudget`]: how much a free cast of several spells may take.

/// What [`crate::Effect::MayCastUpTo`] casts: "up to two instant and/or sorcery spells with
/// total mana value 6 or less". The spells are cast one after another as the effect resolves
/// (see CR 608.2g), and each one's mana value comes off what is left of the total before the
/// next is offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CastBudget {
    /// "Up to [spells] spells".
    pub spells: u8,
    /// "With total mana value [N] or less", read of each spell as it would be on the stack, with
    /// X as 0 (see CR 107.3b). `None` where only the number of spells is limited.
    pub total_mana_value: Option<u8>,
    /// "Copy them. Cast the copies": each spell is a copy of its card, made as it is cast
    /// (see CR 707.12).
    pub copy: bool,
    /// "Cast the copies if able": the player can't decline while a spell can be cast, and
    /// picks only which is next. No other limit of the budget is then read.
    pub if_able: bool,
}

impl CastBudget {
    /// The casts to count on: [`CastBudget::spells`], or two where "cast the copies if able"
    /// states no number, as of the two cards Spelltwine copies.
    pub const fn expected(self) -> u8 {
        if self.if_able && self.spells == u8::MAX {
            2
        } else {
            self.spells
        }
    }
}
