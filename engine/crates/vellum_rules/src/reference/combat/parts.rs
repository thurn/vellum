//! The enumerating reference's model of costs to attack that are not mana (see [CR 508.1h]):
//! whether a set of attackers can be paid for with different permanents, found by trying every
//! one for each. It shares no code with `combat::attack_parts`, which matches them by augmenting
//! paths, but for which permanents a cost accepts.
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//!
//! Implements: none. Reference enumeration for the declaration of attackers.

use crate::bitboard::Bitboard;
use crate::casting::parts::outside_casting;
use crate::continuous::combat_rules::combat_rules_on;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_card::{Governed, Measure};

/// Whether the creature in `slot` owes a cost to attack that is not mana.
pub(super) fn owes<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !costs(s, t, slot).is_empty()
}

/// What can pay each permanent that the creature in `slot` owes.
fn costs<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Vec<Bitboard<L::Slot>> {
    let rules = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::AttackCostPart));
    let mut owed = Vec::new();
    for id in rules.iter() {
        if let Governed::AttackCostPart { cost, .. } = t.rule(id).what
            && let Some((action, chosen)) = cost.paid_to_attack()
            && let Measure::Count(n) = chosen.measure
        {
            let able = outside_casting(s, t, s.turn().active(), slot, action, chosen);
            owed.extend((0..n).map(|_| able));
        }
    }
    owed
}

/// How many permanents the creatures of `chosen` owe together.
pub(super) fn owed<L: Layout>(s: &State<L>, t: &GameTable, chosen: &[L::Slot]) -> u32 {
    let owed = chosen.iter().flat_map(|&slot| costs(s, t, slot)).count();
    u32::try_from(owed).unwrap_or(u32::MAX)
}

/// Whether what the creatures of `chosen` owe can be paid, each permanent once.
pub(super) fn payable<L: Layout>(s: &State<L>, t: &GameTable, chosen: &[L::Slot]) -> bool {
    let owed: Vec<_> = (chosen.iter())
        .flat_map(|&slot| costs(s, t, slot))
        .collect();
    every_way(s, &owed, &mut Vec::new())
}

/// Whether some choice of a permanent for each of `owed` works, those of `taken` being used.
fn every_way<L: Layout>(
    s: &State<L>,
    owed: &[Bitboard<L::Slot>],
    taken: &mut Vec<L::Slot>,
) -> bool {
    let Some((able, rest)) = owed.split_first() else {
        return true;
    };
    let mut able = (s.battlefield().iter().copied()).filter(|&slot| able.contains(slot));
    able.any(|slot| {
        let used = taken.iter().filter(|&&other| other == slot).count() as u64;
        if used >= s.multiplicity(slot) {
            return false;
        }
        taken.push(slot);
        let works = every_way(s, rest, taken);
        taken.pop();
        works
    })
}
