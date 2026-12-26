//! [`CastBudget`]: how much a free cast of several spells may take.

/// What [`crate::Effect::MayCastUpTo`] may cast: "up to two instant and/or sorcery spells with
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
}
