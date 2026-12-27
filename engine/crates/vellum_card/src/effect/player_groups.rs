//! Which [`Players`] are a group that acts one after another.

use super::Players;

impl Players {
    /// Whether this is a group told to do something: "each player", "each opponent" or "each
    /// other" one. A discard counts for each of them apart, as "that player"
    /// ([`crate::Effect::Discard`]).
    pub const fn is_each(self) -> bool {
        matches!(
            self,
            Players::EachPlayer | Players::EachOpponent | Players::EachOther(_)
        )
    }
}
