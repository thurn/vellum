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

    /// "The monarch" (see [CR 726.3](https://yawgatog.com/resources/magic-rules/#R7263)): "Only one
    /// player can be the monarch at a time." Nobody while there is no monarch
    /// ([`crate::Condition::NoMonarch`]). It is read as it is asked, so a trigger on attacking the
    /// monarch ([`crate::Trigger::attacking`]) asks who that is as attackers are declared.
    #[allow(non_upper_case_globals, reason = "card files name it as a variant")]
    pub const Monarch: Players = Players::Who(
        &Players::EachPlayer,
        &crate::Condition::Holds(Players::You, crate::PlayerDesignation::Monarch),
    );

    /// Whether this is a group told to do something: "each player", "each opponent" or "each
    /// other" one. A discard counts for each of them apart, as "that player"
    /// ([`crate::Effect::Discard`]).
    pub const fn is_each(self) -> bool {
        matches!(
            self,
            Players::EachPlayer
                | Players::EachOpponent
                | Players::EachOther(_)
                | Players::OpponentsOfController(_)
        )
    }

    /// Whether it reads what a cost took ([`crate::Objects::Paid`]).
    pub const fn names_paid(&self) -> bool {
        match self {
            Players::ControllerOf(objects)
            | Players::OpponentsOfController(objects)
            | Players::OwnerOf(objects)
            | Players::AttackedByThisTurn(objects) => objects.names_paid(),
            Players::ControllerWhenBlockedBy { attacker, blocker } => {
                attacker.names_paid() || blocker.names_paid()
            }
            Players::EachOther(players)
            | Players::YouAnd(players)
            | Players::NextSeated(players, _) => players.names_paid(),
            Players::Who(players, condition) => players.names_paid() || condition.names_paid(),
            Players::You
            | Players::EachOpponent
            | Players::EachPlayer
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife => false,
        }
    }
}
