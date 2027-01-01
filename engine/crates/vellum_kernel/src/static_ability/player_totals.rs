//! Totals over players that a static ability's amount reads as its layer applies.
//!
//! Implements: none. Reads the players' state for the layers.

use vellum_card::{Amount, Node, Players};

use super::LayerResults;
use crate::layout::Layout;
use crate::player::Player;
use crate::player_set::PlayerSet;
use crate::state::State;

/// Whether the layers' reading of `amount` counts unspent mana of a color: "+1/+1 for each unspent
/// green mana you have".
pub(super) fn reads_unspent_mana(amount: &Amount) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        found |= matches!(node, Node::Amount(Amount::UnspentManaOf(..)));
    });
    found
}

/// The total of `read` over `players`, as a static ability's amount reads unspent mana (see
/// CR 106.4), from the state as the layers apply.
pub(super) fn each_total<L: Layout>(
    s: &State<L>,
    players: Players,
    results: &impl LayerResults,
    read: impl Fn(&Player<L>) -> i64,
) -> i64 {
    // Read as the layer applies ([`reads_results`]), so this is the controller after
    // layer 2: a permanent another player gained control of reads that player's mana.
    let controller = results.you();
    let who = match players {
        Players::You => PlayerSet::only(controller),
        // See CR 102.1: "A player is one of the people in the game."
        Players::EachPlayer => s.players(),
        // "Each other player" includes a teammate, who is no opponent.
        Players::EachOther(Players::You) => s.players().without(controller),
        Players::EachOpponent
        | Players::Target(_)
        | Players::YouAndTarget(_)
        | Players::ControllerOf(_)
        | Players::OpponentsOfController(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::ModeChooser
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::NotedInDraft(_)
        | Players::LeastLife
        | Players::EachTeammate
        | Players::Who(..)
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
        | Players::EachOther(_) => s.opponents_of(controller),
    };
    who.in_seat_order()
        .map(|p| read(s.player(p)))
        .fold(0i64, i64::saturating_add)
}
