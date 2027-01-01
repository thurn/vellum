//! Conditions of a static ability on when in the turn it applies ([`Condition::TurnOf`] and
//! [`Condition::During`]).
//!
//! Implements: none. Reads the turn for the conditions of the parent module.

use vellum_card::{Amount, Condition, Objects, Players, TurnPhase, TurnPoint};

use crate::layout::Layout;
use crate::state::State;

use super::super::LayerResults;

/// The players of a "during your turn" or "during an opponent's turn" that a static ability's
/// condition can say ([`Condition::TurnOf`]): you, or each opponent, of the permanent's
/// controller. `None` for any other player, which the card table refuses.
pub(super) const fn turn_of(players: Players) -> Option<Players> {
    match players {
        Players::You | Players::EachOpponent => Some(players),
        Players::EachPlayer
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
        | Players::EachOther(_) => None,
    }
}

/// Whether `condition` asks whose turn it is ([`Condition::TurnOf`], and [`Condition::During`]
/// of a player's turn), whether it is an extra turn ([`Condition::IsExtraTurn`]), whether the permanent entered this turn
/// ([`Condition::EnteredThisTurn`]), what a player cast this turn
/// ([`Condition::CastSpellThisTurn`]), attacked with ([`Condition::AttackedWithAtLeast`]) or put a
/// counter on ([`Condition::PutCounterOnThisTurn`]), or compares a tally of the
/// turn ([`Amount::Tally`]), which the beginning of a turn changes ([`super::super::Inputs::TURN`]).
/// A tally also changes during the turn, which marks the results stale while the layers read
/// one ([`crate::trackers::Tallies::in_layers`]).
pub(super) fn asks_turn(condition: &Condition) -> bool {
    condition.any(&|c| {
        matches!(
            c,
            Condition::TurnOf(_)
                | Condition::IsExtraTurn
                | Condition::During { turn: Some(_), .. }
                | Condition::EnteredThisTurn(Objects::This)
                | Condition::EnteredThisTurnUnder { .. }
                | Condition::CastSpellThisTurn(..)
                | Condition::AttackedWithAtLeast(..)
                | Condition::PutCounterOnThisTurn(..)
        ) || matches!(
            c,
            Condition::Compare(Amount::Tally(..), _, _)
                | Condition::Compare(_, _, Amount::Tally(..))
        )
    })
}

/// Whether `condition` asks which step the turn is in ([`Condition::During`]), which the
/// beginning of a step changes ([`super::super::Inputs::STEP`]).
pub(super) fn asks_step(condition: &Condition) -> bool {
    condition.any(&|c| matches!(c, Condition::During { .. }))
}

/// Whether a static ability's condition can name the players of `turn`, whose turn a
/// [`Condition::During`] asks for: nobody's in particular, or those of [`turn_of`].
pub(super) fn during_supported(turn: Option<Players>) -> bool {
    turn.is_none_or(|players| turn_of(players).is_some())
}

/// Whether the active player is one of `players` ([`turn_of`]) of the permanent's controller
/// (see [CR 102.1]): "The active player is the player whose turn it is." Read of the
/// controller after layer 2, as a life total is.
///
/// [CR 102.1]: https://yawgatog.com/resources/magic-rules/#R1021
pub(super) fn is_turn_of<L: Layout>(
    s: &State<L>,
    players: Players,
    results: &impl LayerResults,
) -> bool {
    let yours = s.turn().active() == results.you();
    yours == matches!(turn_of(players), Some(Players::You))
}

/// Whether the turn is at `point`, and is a turn of one of `turn`'s players if it names some:
/// "during your end step" (see [CR 500.1]): "A turn consists of five phases, in this order:
/// beginning, precombat main, combat, postcombat main, and ending." The effect applies only
/// while that is so (see [CR 611.3a]): "A continuous effect generated by a static ability
/// isn't 'locked in'; it applies at any given moment to whatever its text indicates."
///
/// [CR 500.1]: https://yawgatog.com/resources/magic-rules/#R5001
/// [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
#[cold]
#[inline(never)]
pub(super) fn during<L: Layout>(
    s: &State<L>,
    turn: Option<Players>,
    point: TurnPoint,
    results: &impl LayerResults,
) -> bool {
    let now = s.turn();
    turn.is_none_or(|players| is_turn_of(s, players, results))
        && match point {
            TurnPoint::Step(step) => now.step() == step,
            TurnPoint::Phase(phase) => TurnPhase::of(now.step()) == phase,
            TurnPoint::BeforeStep(step) => {
                s.compare_named_step(now.number(), step) == std::cmp::Ordering::Less
            }
            TurnPoint::InPhaseBefore(step) => now.step().is_in_phase_before(step),
            TurnPoint::AfterStep(step) => {
                s.compare_named_step(now.number(), step) == std::cmp::Ordering::Greater
            }
            TurnPoint::AfterBlockersDeclared => now.after_blockers_declared(),
        }
}
