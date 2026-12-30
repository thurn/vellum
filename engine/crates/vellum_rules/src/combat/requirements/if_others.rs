//! "If a creature you control attacks, this creature also attacks if able."
//! ([`vellum_card::Governed::AttacksIfOthersAttack`]): a requirement of one creature that asks
//! nothing of a declaration with no attacker (see [CR 508.1d]): "The active player checks each
//! creature they control to see whether it's affected by any requirements (effects that say a creature
//! attacks if able, or that it attacks if some condition is met)."
//!
//! A declaration with the creature obeys it, and so does one with no attacker, so it is counted as
//! [`super::toll`] counts the same requirement of every creature: one more for the creature in each
//! declaration it is part of, while declaring no attacker stays legal if the other requirements ask
//! nothing. Attacking by itself the creature obeys it too, so nothing makes the others join it.
//!
//! In a game with no card that says it, [`count`] is one test.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use crate::continuous::combat_rules::{combat_requirement_count, combat_rules_on};
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether some card of the game says it.
#[inline]
pub(super) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::AttacksIfOthersAttack).is_empty()
}

/// How many abilities say it of the creature in `slot` now, each a requirement of its own.
#[inline]
pub(super) fn count<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    if possible(t) {
        count_in_force(s, t, slot)
    } else {
        0
    }
}

/// [`count`] in a game with a card that says it.
#[cold]
#[inline(never)]
fn count_in_force<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    let rules = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::AttacksIfOthersAttack));
    let count = combat_requirement_count(s, t, slot, rules);
    u32::try_from(count).expect("fewer requirements than fit in u32")
}
