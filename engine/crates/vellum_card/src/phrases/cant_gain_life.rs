//! "[Players] can't gain life" for a while.

use crate::{Duration, Effect, Governed, PlayerRules, Players, RuleChange, SpecIx, When};

/// "[Players] can't gain life [duration]" from a resolving spell or ability: Skullcrack's
/// "Players can't gain life this turn" ([`Duration::EndOfTurn`]), and Stigma Lasher's and
/// Screaming Nemesis's "that player can't gain life for the rest of the game"
/// ([`Duration::Indefinite`]), which lasts after its source leaves the battlefield. A static
/// "Players can't gain life." is [`Ability::rule_change`] of
/// [`PlayerRules::CANT_GAIN_LIFE`].
///
/// # Panics
///
/// At compile time, for players with no rule change below: you, each opponent, each player,
/// that player, and the first four targets.
pub const fn cant_gain_life(players: Players, duration: Duration) -> Effect {
    const fn of(players: Players) -> RuleChange {
        RuleChange {
            players,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }
    }
    static YOU: RuleChange = of(Players::You);
    static OPPONENTS: RuleChange = of(Players::EachOpponent);
    static EVERYONE: RuleChange = of(Players::EachPlayer);
    static THAT_PLAYER: RuleChange = of(Players::ThatPlayer);
    static TARGETS: [RuleChange; 4] = [
        of(Players::Target(SpecIx::new(0))),
        of(Players::Target(SpecIx::new(1))),
        of(Players::Target(SpecIx::new(2))),
        of(Players::Target(SpecIx::new(3))),
    ];
    let rule = match players {
        Players::You => &YOU,
        Players::EachOpponent => &OPPONENTS,
        Players::EachPlayer => &EVERYONE,
        Players::ThatPlayer => &THAT_PLAYER,
        Players::Target(n) if (n.get() as usize) < TARGETS.len() => &TARGETS[n.get() as usize],
        Players::Target(_)
        | Players::YouAndTarget(_)
        | Players::ControllerOf(_)
        | Players::OpponentsOfController(_)
        | Players::OwnerOf(_)
        | Players::SubgameNonwinners
        | Players::ClashOpponent
        | Players::RightOfController
        | Players::NextSeated(..)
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
        | Players::ControllerWhenBlockedBy { .. }
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::VotingWithYou(_)
        | Players::YouAnd(_)
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::HighestRollers
        | Players::WithNumber(_)
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. }
        | Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_)
        | Players::ControllingMostPermanents
        | Players::EachOther(_)
        | Players::Enchanted
        | Players::DefendingPlayer
        | Players::ModeChooser
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::NotedInDraft(_)
        | Players::LeastLife
        | Players::EachTeammate
        | Players::Who(..) => {
            panic!("cant_gain_life has no rule change for these players")
        }
    };
    Effect::ChangeRule { rule, duration }
}
