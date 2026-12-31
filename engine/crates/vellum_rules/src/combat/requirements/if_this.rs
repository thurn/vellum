//! "If this creature attacks, all creatures you control attack if able."
//! ([`vellum_card::Governed::AllAttackIfThisDoes`]): a requirement on every creature of the attacking
//! player that asks nothing until the creature with the ability is declared (see [CR 508.1d]): "The
//! active player checks each creature they control to see whether it's affected by any requirements
//! (effects that say a creature attacks if able, or that it attacks if some condition is met)."
//!
//! Once it is declared, it counts one requirement for each creature, as [`super::toll`] counts those
//! that any attacker makes, so the declaration goes on until as many creatures attack as can. Before
//! that it counts none: the creature may be declared wherever the other requirements let it be, and a
//! declaration without it asks nothing of the others. A creature that is attacking though nobody
//! declared it entered the battlefield after the declaration, which is over then.
//!
//! In a game with no card that says it, [`count`] is one test.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use crate::continuous::combat_rules::{combat_requirement_count, combat_rules_on};
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// How many abilities of the creatures declared so far say it, each a requirement of its own on every
/// creature of the active player. None where teams share their turns ([`super::together`]).
#[inline]
pub(super) fn count<L: Layout>(s: &State<L>, t: &GameTable) -> u32 {
    let of_kind = t.rules_of(RuleKind::AllAttackIfThisDoes);
    if of_kind.is_empty() || s.shares_turns() {
        0
    } else {
        count_declared(s, t, of_kind)
    }
}

/// [`count`] in a game with a card that says it.
#[cold]
#[inline(never)]
fn count_declared<L: Layout>(s: &State<L>, t: &GameTable, of_kind: Rules) -> u32 {
    (s.battlefield().iter())
        .filter(|&&slot| s.object(slot).is_attacking())
        .map(|&slot| said_by(s, t, slot, of_kind))
        .sum()
}

/// How many abilities of the creature in `slot` say it.
pub(super) fn said_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> u32 {
    let rules = combat_rules_on(s, t, slot).common(of_kind);
    let count = combat_requirement_count(s, t, slot, rules);
    u32::try_from(count).expect("fewer requirements than fit in u32")
}
