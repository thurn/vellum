//! Which targets an instruction about a spell or ability on the stack may name.

use crate::Filter;
use crate::effect::Objects;
use crate::ids::Zone;

/// Whether a [`crate::StackEffect::ChangeTargets`] of `of` changes what `ability` targets on
/// the stack, as [`Malformed::ChangeTargets`] says: `of` is a target spell or ability, and
/// "change the target" is said only of one with a single target, which has one target to
/// change (see CR 115.7a).
pub(super) const fn change_targets_ok(
    ability: &crate::Ability,
    of: &Objects,
    how: &crate::TargetChange,
) -> bool {
    let Objects::Target(n) = of else {
        // The copies the instruction before made, whose targets are reselected with the spell's.
        return matches!(
            (of, how),
            (
                Objects::Those,
                crate::TargetChange::ReselectAtRandomExcluding(_)
            )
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
            crate::TargetChange::ChangeTheTarget => spec.single_target,
            crate::TargetChange::ChooseNew
            | crate::TargetChange::ChangeOneTo(_)
            | crate::TargetChange::ReselectAtRandomExcluding(_) => true,
        }
}

/// Whether `of` is one of `ability`'s targets that can choose a spell, as
/// [`crate::StackEffect::GainControl`] and [`crate::StackEffect::CounterThenMayCopy`] need.
pub(super) const fn targets_a_spell(ability: &crate::Ability, of: &Objects) -> bool {
    let Objects::Target(n) = of else {
        return false;
    };
    let targets = ability.targets();
    n.index() < targets.len() && targets[n.index()].kind.spells()
}

/// Whether `to` is every permanent of a filter that says the triggering spell could target it:
/// "each other creature you control that the spell could target".
pub(super) const fn each_it_could_target(to: Objects) -> bool {
    let (Objects::Other(&Objects::All { zone, filter }) | Objects::All { zone, filter }) = to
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
