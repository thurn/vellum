//! Which [`Players`] are a group that acts one after another.

use super::Players;

impl Players {
    /// "Each of your teammates"
    /// ([CR 102.3](https://yawgatog.com/resources/magic-rules/#R1023)): "In a multiplayer game
    /// between teams, a player's teammates are the other players on their team, and the
    /// player's opponents are all players not on their team." No game here has teams, so
    /// everyone is an opponent or you, and this is nobody: everyone but each player. Imperial
    /// Mask.
    pub const EACH_TEAMMATE: Players = Players::EachOther(&Players::EachPlayer);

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
