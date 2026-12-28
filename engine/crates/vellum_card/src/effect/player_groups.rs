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

    /// Whether it reads what a cost took ([`crate::Objects::Paid`]).
    pub const fn names_paid(&self) -> bool {
        match self {
            Players::ControllerOf(objects)
            | Players::OwnerOf(objects)
            | Players::AttackedByThisTurn(objects) => objects.names_paid(),
            Players::EachOther(players) => players.names_paid(),
            Players::Who(players, condition) => players.names_paid() || condition.names_paid(),
            Players::You
            | Players::EachOpponent
            | Players::EachPlayer
            | Players::Target(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::LeastLife => false,
        }
    }
}
