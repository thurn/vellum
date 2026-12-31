//! The tone of an effect that waits: for the next time something happens, or for an extra turn.

use super::{ToneAcc, is_target_obj, is_target_player};
use crate::effect::{NextTime, Players};
use crate::index::SpecIx;
use crate::target::TargetTone;

/// Skipping an untap step or keeping permanents tapped through one harms the player, and
/// adapting again helps the creature.
pub(super) const fn tone(next: NextTime, target: SpecIx) -> ToneAcc {
    match next {
        NextTime::SkipUntapStep(player)
        | NextTime::SkipDrawStep(player)
        | NextTime::SkipPhase(player, _)
        | NextTime::SkipPhaseThisTurn(player, _)
        | NextTime::SkipTurn(player)
        | NextTime::KeepTapped(player, _)
        | NextTime::KeepAllTapped(player, _)
            if is_target_player(player, target) =>
        {
            ToneAcc::One(TargetTone::Harmful)
        }
        NextTime::TapAndSkipUntapOf { player, .. } | NextTime::SkipUntapOf { player, .. }
            if is_target_player(player, target) =>
        {
            ToneAcc::One(TargetTone::Harmful)
        }
        NextTime::TapAndSkipUntapOf { objects, .. } | NextTime::SkipUntapOf { objects, .. }
            if is_target_obj(objects, target) =>
        {
            ToneAcc::One(TargetTone::Harmful)
        }
        NextTime::ReturnAsYouUntap(objects) | NextTime::SkipUntaps { objects, .. }
            if is_target_obj(objects, target) =>
        {
            ToneAcc::One(TargetTone::Harmful)
        }
        NextTime::AdaptAsBare(objects) | NextTime::SurviveDestruction(objects)
            if is_target_obj(objects, target) =>
        {
            ToneAcc::One(TargetTone::Beneficial)
        }
        NextTime::SkipUntapStep(_)
        | NextTime::SkipDrawStep(_)
        | NextTime::SkipPhase(..)
        | NextTime::SkipPhaseThisTurn(..)
        | NextTime::SkipTurn(_)
        | NextTime::AdaptAsBare(_)
        | NextTime::SurviveDestruction(_)
        | NextTime::ReturnAsYouUntap(_)
        | NextTime::KeepTapped(..)
        | NextTime::KeepAllTapped(..)
        | NextTime::TapAndSkipUntapOf { .. }
        | NextTime::SkipUntapOf { .. }
        | NextTime::SkipUntaps { .. }
        | NextTime::LoseGame { .. } => ToneAcc::None,
    }
}

/// Taking an extra turn helps the player.
pub(super) const fn extra_turn(player: Players, target: SpecIx) -> ToneAcc {
    if is_target_player(player, target) {
        ToneAcc::One(TargetTone::Beneficial)
    } else {
        ToneAcc::None
    }
}
