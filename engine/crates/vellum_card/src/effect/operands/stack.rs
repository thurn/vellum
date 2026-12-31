//! The operands of an instruction about spells and abilities on the stack.

use super::Operands;
use crate::{StackEffect, TargetChange};

/// The operands of an [`crate::Effect::OnStack`].
pub(super) const fn on_stack(instruction: &StackEffect) -> Operands<'_> {
    match instruction {
        StackEffect::Ward
        | StackEffect::CounterOpponentsUnlessPaid(_)
        | StackEffect::CounterOpposingEntries
        | StackEffect::CopyControlledExceptSelf
        | StackEffect::RetargetAnyOthers
        | StackEffect::ExileOtherSpellsAndCounterAbilities => Operands::NONE,
        StackEffect::CounterAbilities(players) => Operands::of_players(players),
        StackEffect::ChangeTargets { of, how } => Operands {
            players: if let TargetChange::ChooseNewBy(by) = how {
                Some(by)
            } else {
                None
            },
            to: match how {
                TargetChange::ChangeOneTo(to) | TargetChange::ChangeAllTo(to) => Some(to),
                TargetChange::ChangeTheTarget
                | TargetChange::ChangeTheTargetToPlayer
                | TargetChange::ChangeSingleTargetToAnotherCreature { .. }
                | TargetChange::ChangeEveryTarget
                | TargetChange::ChooseNew
                | TargetChange::ChooseNewBy(_)
                | TargetChange::ReselectAtRandom
                | TargetChange::ReselectAtRandomExcluding(_) => None,
            },
            filter: if let TargetChange::ReselectAtRandomExcluding(f) = how {
                Some(f)
            } else {
                None
            },
            ..Operands::of_objects(of)
        },
        StackEffect::RetargetByGreatestReveal { of, silent } => Operands {
            filter: Some(silent),
            ..Operands::of_objects(of)
        },
        StackEffect::GainControl { of: spells }
        | StackEffect::GainsRebound(spells)
        | StackEffect::PlotAsResolves(spells)
        | StackEffect::ExileAndReturnAtEndStep(spells)
        | StackEffect::ExileOnResolveWith(spells, _)
        | StackEffect::SuspendAsResolves(spells, _)
        | StackEffect::MayExileLinkedAsResolves(spells)
        | StackEffect::CopyForEachPermanentOrPlayer(spells)
        | StackEffect::DoubleX(spells)
        | StackEffect::SetX { target: spells, .. }
        | StackEffect::CounterToLibraryEnd(spells)
        | StackEffect::CounterToLibraryBottom(spells)
        | StackEffect::CounterOntoBattlefield(spells, _) => Operands::of_objects(spells),
        StackEffect::CopyForPaidTargets(_) | StackEffect::CopyForOtherOpponents => {
            Operands::of_objects(&crate::effect::Objects::TriggeredOn)
        }
        StackEffect::CounterThenMayCopy { spell, condition } => Operands {
            condition: Some(condition),
            ..Operands::of_objects(spell)
        },
        StackEffect::ExileRemembered { spell, count, .. } => Operands {
            amount: Some(count),
            ..Operands::of_objects(spell)
        },
        StackEffect::PutRemembered { card, player } => Operands {
            players: Some(player),
            ..Operands::of_objects(card)
        },
        StackEffect::CopyTargeting { of, to } => Operands {
            to: Some(to),
            ..Operands::of_objects(of)
        },
        StackEffect::CopyForEachLegal { of, among } => Operands {
            to: Some(*among),
            ..Operands::of_objects(of)
        },
    }
}
