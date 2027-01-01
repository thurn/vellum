//! Replacement of draws: whether the engine handles what happens instead directly or as
//! instructions ([`instead_of_drawing`]).
//!
//! Implements: none. Checks whether the engine supports a draw replacement effect definition.

use vellum_card::{Ability, Behavior, CardDef, Effect, Players, TurnEffect};

use super::Unreplaced;
use crate::event::{ReplacementKind, Replaces};

/// What a replacement of a draw has happen instead, as the engine does it.
#[derive(Clone, Copy, Debug)]
pub enum Instead {
    /// These players win the game.
    Win(Players),
    /// These players lose the game.
    Lose(Players),
    /// The ability's body is carried out, as a resolution carries out instructions, with
    /// "that player" the player who would have drawn: "that player discards a card instead".
    Instructions,
}

/// What `ability`, a replacement of draws ([`vellum_card::Replaced::Draw`]), has happen instead of
/// a draw, or why the engine cannot do it. The players are read for the permanent's controller
/// ([`crate::filter::is_for`]).
pub fn instead_of_drawing(ability: &Ability) -> Result<Instead, Unreplaced> {
    let (instead, players) = match ability.body() {
        Behavior::Data(&Effect::Turn(TurnEffect::WinGame(players))) => {
            (Instead::Win(players), players)
        }
        Behavior::Data(&Effect::Turn(TurnEffect::LoseGame(players))) => {
            (Instead::Lose(players), players)
        }
        Behavior::Data(_) => return Ok(Instead::Instructions),
        Behavior::Custom(_) => return Err(Unreplaced::Instead),
    };
    match players {
        Players::You | Players::EachOpponent | Players::EachPlayer => Ok(instead),
        Players::Target(_)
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
        | Players::EachOther(_) => Err(Unreplaced::Players),
    }
}

/// The kinds of event that `ability`, a replacement of draws, replaces. The player who draws is
/// asked about an `optional` one, so a run of a game with one must be able to wait for the answer,
/// whatever its instructions are.
pub(super) fn draw_kinds(ability: &Ability, optional: bool) -> Result<Replaces, Unreplaced> {
    let draw = Replaces::NONE | ReplacementKind::Draw;
    match instead_of_drawing(ability)? {
        Instead::Instructions => Ok(draw | ReplacementKind::DrawInstructions),
        Instead::Win(_) | Instead::Lose(_) if optional => Err(Unreplaced::Instead),
        Instead::Win(_) | Instead::Lose(_) => Ok(draw),
    }
}

/// Whether `ability` replaces draws.
#[inline]
pub fn replaces_draws(ability: &Ability) -> bool {
    ability.replaces_draws()
}

/// Whether a spell or ability of the card replaces a player's next draw as it resolves
/// ([`Effect::ReplaceNextDraw`]).
pub(super) fn starts_next_draw(def: &CardDef) -> bool {
    (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(Ability::data_effects)
        .any(|effect| effect.any(&|e| matches!(e, Effect::ReplaceNextDraw { .. })))
}

/// Whether a spell or ability of the card replaces its controller's next loss of the game as it
/// resolves ([`vellum_card::NextTime::LoseGame`]).
pub(super) fn starts_next_loss(def: &CardDef) -> bool {
    (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .flat_map(Ability::data_effects)
        .any(|effect| effect.any(&|e| e.next_loss().is_some()))
}
