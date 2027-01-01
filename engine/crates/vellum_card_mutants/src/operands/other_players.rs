//! Who else an instruction could name: the nearest players to those it does.

use vellum_card::Players;

use super::Neighbours;

/// [`super::players`], recording no site.
pub(super) fn other_players(player: Players) -> Neighbours<Players> {
    const SIMPLE: [Players; 3] = [Players::You, Players::EachOpponent, Players::EachPlayer];
    match player {
        Players::You | Players::EachOpponent | Players::EachPlayer => SIMPLE
            .into_iter()
            .filter(|&p| p != player)
            .map(|p| (format!("Players::{p:?}"), p))
            .collect(),
        Players::SubgameNonwinners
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
        | Players::SacrificedThisWay
        | Players::AttackedThisTurn
        | Players::ControllerWhenBlockedBy { .. }
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::HighestRollers
        | Players::WithNumber(_)
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. } => SIMPLE
            .into_iter()
            .map(|p| (format!("Players::{p:?}"), p))
            .collect(),
        // Those who voted otherwise, and "you" or "the others" alone of "you and" the others.
        Players::VotingWithYou(with) => [Players::VotingWithYou(!with), Players::You]
            .into_iter()
            .map(|p| (format!("Players::{p:?}"), p))
            .collect(),
        Players::NextSeated(of, left) => [Players::NextSeated(of, !left), Players::You]
            .into_iter()
            .map(|p| (format!("Players::{p:?}"), p))
            .collect(),
        Players::YouAnd(others) => [*others, Players::You]
            .into_iter()
            .map(|p| (format!("Players::{p:?}"), p))
            .collect(),
        // And whoever could not, the controller too.
        Players::OpponentsUnable => SIMPLE
            .into_iter()
            .chain([Players::Unable])
            .map(|p| (format!("Players::{p:?}"), p))
            .collect(),
        // Every opponent, whether or not the source damaged them or they attacked.
        Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_)
        | Players::ControllingMostPermanents => {
            vec![("Players::EachOpponent".to_owned(), Players::EachOpponent)]
        }
        Players::ControllerOf(o) => vec![("Players::OwnerOf".to_owned(), Players::OwnerOf(o))],
        Players::OpponentsOfController(o) => vec![
            ("Players::ControllerOf".to_owned(), Players::ControllerOf(o)),
            ("Players::EachOpponent".to_owned(), Players::EachOpponent),
        ],
        Players::OwnerOf(o) => vec![("Players::ControllerOf".to_owned(), Players::ControllerOf(o))],
        // "Each player" for "target player": in a two-player game the other player acts too. "Each
        // opponent" is all "target opponent" can choose, and "you" may be whom a scenario targets.
        Players::Target(_) | Players::YouAndTarget(_) => {
            vec![("Players::EachPlayer".to_owned(), Players::EachPlayer)]
        }
        // In a two-player game no scenario could tell each opponent from the defending player.
        Players::ThatPlayer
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
        | Players::Who(..) => Vec::new(),
    }
}

/// Candidate alternate choosers for `player`, recording no site.
pub(super) fn other_chooser(player: Players) -> Neighbours<Players> {
    match player {
        Players::You => vec![("Players::EachOpponent".to_owned(), Players::EachOpponent)],
        // A card outside the battlefield often has no controller distinct from its owner.
        Players::EachOpponent
        | Players::Target(_)
        | Players::YouAndTarget(_)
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
        | Players::ControllerWhenBlockedBy { .. }
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. }
        | Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_)
        | Players::ControllingMostPermanents
        | Players::ControllerOf(_)
        | Players::OpponentsOfController(_)
        | Players::OwnerOf(_) => vec![("Players::You".to_owned(), Players::You)],
        _ => other_players(player),
    }
}
