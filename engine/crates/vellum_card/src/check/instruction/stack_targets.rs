//! Which targets an instruction about a spell or ability on the stack may name.

use crate::Filter;
use crate::check::{Checked, Malformed};
use crate::effect::Objects;
use crate::ids::Zone;

/// Whether a [`crate::StackEffect::ChangeTargets`] of `of` changes what `ability` targets on
/// the stack, as [`Malformed::ChangeTargets`] says: `of` is a target spell or ability, or the
/// spell that `ability` is of while it works only on the stack, and
/// "change the target" is said only of one with a single target, which has one target to
/// change (see CR 115.7a).
pub(super) const fn change_targets_ok(
    ability: &crate::Ability,
    of: &Objects,
    how: &crate::TargetChange,
) -> bool {
    // "You may choose a new target for it", of the spell that has the ability on the stack.
    if matches!((of, how), (Objects::This, crate::TargetChange::ChooseNew))
        && matches!(ability.kind(), crate::AbilityKind::Activated)
        && crate::ZoneSet::STACK.includes(ability.zones())
    {
        return true;
    }
    let Objects::Target(n) = of else {
        // The copies the instruction before made, whose targets are reselected with the spell's.
        return matches!(
            (of, how),
            (
                Objects::Those,
                crate::TargetChange::ReselectAtRandomExcluding(_)
            )
        ) || matches!(
            (of, how),
            (Objects::TriggeredOn, crate::TargetChange::ReselectAtRandom)
        ) && matches!(
            ability.trigger(),
            Some(crate::Trigger {
                event: crate::TriggerEvent::PutOntoStack | crate::TriggerEvent::ChoosesTargets,
                ..
            })
        ) || crate::check::history::changes_cast_spell(ability, of, how);
    };
    let targets = ability.targets();
    if n.index() >= targets.len() {
        return false;
    }
    let spec = targets[n.index()];
    let on_stack = spec.kind.spells() || spec.kind.abilities().is_some();
    on_stack
        && match how {
            crate::TargetChange::ChangeTheTarget | crate::TargetChange::ChangeTheTargetToPlayer => {
                spec.single_target || matches!(spec.filter, Filter::Targets { only: true, .. })
            }
            crate::TargetChange::ChangeEveryTarget
            | crate::TargetChange::ChooseNew
            | crate::TargetChange::ChooseNewBy(_)
            | crate::TargetChange::ChangeOneTo(_)
            | crate::TargetChange::ChangeAllTo(_)
            | crate::TargetChange::ChangeSingleTargetToAnotherCreature { .. }
            | crate::TargetChange::ReselectAtRandom
            | crate::TargetChange::ReselectAtRandomExcluding(_) => true,
        }
}

/// Whether `of` is one of `ability`'s targets that can choose a spell, as
/// [`crate::StackEffect::GainControl`], [`crate::StackEffect::CounterThenMayCopy`] and
/// [`crate::StackEffect::CopyForEachPermanentOrPlayer`] need.
pub(super) const fn targets_a_spell(ability: &crate::Ability, of: &Objects) -> bool {
    let Objects::Target(n) = of else {
        return false;
    };
    let targets = ability.targets();
    n.index() < targets.len() && targets[n.index()].kind.spells()
}

/// Whether `to` is every permanent of a filter that says the triggering spell could target it:
/// "each other creature you control that the spell could target".
const fn each_it_could_target(to: Objects) -> bool {
    let (Objects::Other(&(Objects::All { zone, filter } | Objects::InZoneOf { zone, filter, .. }))
    | Objects::All { zone, filter }) = to
    else {
        return false;
    };
    let (Zone::Battlefield, Filter::All(parts)) = (zone, filter) else {
        return false;
    };
    let mut i = 0;
    while i < parts.len() {
        if matches!(parts[i], Filter::CouldBeTargetedBy(&Objects::TriggeredOn)) {
            return true;
        }
        i += 1;
    }
    false
}

/// A copy of the spell that made the ability trigger, aimed at this permanent, those chosen, or
/// each other one it could target.
pub(super) const fn copies_the_trigger(copy: crate::StackEffect) -> Result<(), super::Malformed> {
    let ok = match copy {
        crate::StackEffect::CopyTargeting { of, to } => {
            matches!(of, Objects::TriggeredOn)
                && (matches!(to, Objects::This | Objects::Those) || each_it_could_target(to))
        }
        crate::StackEffect::CopyForEachLegal { of, among } => {
            matches!(of, Objects::TriggeredOn) && each_it_could_target(*among)
        }
        crate::StackEffect::CopyForPaidTargets(_) | crate::StackEffect::CopyForOtherOpponents => {
            true
        }
        // No other instruction is a copy of what triggered the ability.
        crate::StackEffect::Ward
        | crate::StackEffect::ChangeTargets { .. }
        | crate::StackEffect::GainControl { .. }
        | crate::StackEffect::GainsRebound(_)
        | crate::StackEffect::PlotAsResolves(_)
        | crate::StackEffect::ExileAndReturnAtEndStep(_)
        | crate::StackEffect::ExileOnResolveWith(..)
        | crate::StackEffect::SuspendAsResolves(..)
        | crate::StackEffect::MayExileLinkedAsResolves(_)
        | crate::StackEffect::CounterOpposingEntries
        | crate::StackEffect::CounterAbilities(_)
        | crate::StackEffect::RetargetAnyOthers
        | crate::StackEffect::RetargetByGreatestReveal { .. }
        | crate::StackEffect::ExileOtherSpellsAndCounterAbilities
        | crate::StackEffect::CopyForEachPermanentOrPlayer(_)
        | crate::StackEffect::CopyControlledExceptSelf
        | crate::StackEffect::DoubleX(_)
        | crate::StackEffect::SetX { .. }
        | crate::StackEffect::CounterOpponentsUnlessPaid(_)
        | crate::StackEffect::CounterThenMayCopy { .. }
        | crate::StackEffect::CounterToLibraryEnd(_)
        | crate::StackEffect::CounterToLibraryBottom(_)
        | crate::StackEffect::CounterOntoBattlefield(..)
        | crate::StackEffect::ExileRemembered { .. }
        | crate::StackEffect::PutRemembered { .. } => false,
    };
    if ok {
        Ok(())
    } else {
        Err(super::Malformed::NotYet(
            "a copy that targets something else",
        ))
    }
}

/// "The target or targets" of [`crate::StackEffect::RetargetByGreatestReveal`] are those that were
/// just chosen, so its ability triggers on the choice.
pub(super) const fn retargets_what_was_targeted(ability: &crate::Ability, of: &Objects) -> Checked {
    let chosen = matches!(
        ability.trigger(),
        Some(crate::Trigger {
            event: crate::TriggerEvent::ChoosesTargets,
            ..
        })
    );
    if chosen && matches!(of, Objects::TriggeredOn) {
        Ok(())
    } else {
        Err(Malformed::ChangeTargets)
    }
}
