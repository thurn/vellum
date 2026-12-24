//! What a stack entry checks as it begins to resolve: which of its targets are still legal,
//! and whether a triggered ability's intervening "if" still holds.
//!
//! Implements: none. The parent module declares these rules.

use crate::card::{Ability, AbilityKind};
use crate::layout::{Layout, Queue};
use crate::state::{PendingTrigger, StackEntry, StackItem, State, TargetPlaces, placed};
use crate::table::GameTable;
use crate::{casting, interpret};

/// The targets of `entry` that are still legal as it begins to resolve, by their places in
/// the entry's list
/// ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)): "If the spell or ability
/// specifies targets, it checks whether the targets are still legal." Found once: whether it
/// resolves at all and what effect data may act on both read this.
pub fn legal_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: &Ability,
) -> TargetPlaces<L> {
    if entry.targets.is_empty() {
        return TargetPlaces::default();
    }
    if t.can(crate::table::Capability::ModalSpells)
        && let Some(modal) = ability.modes()
    {
        return casting::modal::legal_targets(s, t, entry, modal);
    }
    let mut legal = TargetPlaces::default();
    for (place, target) in placed(entry.targets.as_slice()) {
        if casting::still_legal(s, t, entry, ability, target) {
            legal.insert(place);
        }
    }
    legal
}

/// Whether a triggered ability's intervening "if" no longer holds as it resolves
/// (see [CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)): "If the ability triggers,
/// it checks the stated condition again as it resolves. If the condition isn't true at that
/// time, the ability is removed from the stack and does nothing."
pub(in crate::stack) fn condition_fails<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: &Ability,
) -> bool {
    if ability.kind() != AbilityKind::Triggered || ability.condition().is_none() {
        return false;
    }
    // A "while" condition is part of the event that already happened.
    if ability.condition_settled_at_trigger() {
        return false;
    }
    let StackItem::Triggered { of, info } = entry.item else {
        unreachable!("a triggered ability's entry");
    };
    !interpret::condition_holds(
        s,
        t,
        &PendingTrigger {
            of,
            info,
            words: Some(entry.words),
            batch: entry.batch,
        },
        ability,
    )
}
