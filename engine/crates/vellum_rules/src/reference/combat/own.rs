//! The enumerating reference's model of the mana that a creature's own rules make attacking and
//! blocking with it cost (see [CR 508.1h], see [CR 509.1d]), read from the abilities of the
//! permanents that say so. It shares no code with `combat::own_cost`, which reads the index of rules
//! in force.
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
//!
//! Implements: none. Reference enumeration for the declarations of attackers and blockers.

use crate::card::{AbilityKind, ManaCost};
use crate::continuous::combat_rules::add_checked;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_card::{Governed, Objects};

/// Whether some card of the game says it.
pub(super) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::CombatCost).is_empty()
}

/// Whether attacking or blocking with the creature in `slot` costs mana.
pub(super) fn owes<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    !total(s, t, &[slot]).is_some_and(ManaCost::is_zero)
}

/// What the creatures of `declared` cost together. `None` where a cost can't be said.
pub(super) fn total<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: &[L::Slot],
) -> Option<ManaCost> {
    let mut sum = ManaCost::NONE;
    for &maker in s.battlefield() {
        for (index, ability) in s.abilities(t, maker) {
            let Some(Governed::CombatCost(creature, cost)) = ability.rule().map(|rule| rule.what)
            else {
                continue;
            };
            let about = if creature == Objects::This {
                Some(maker)
            } else {
                s.object(maker).attached_to()
            };
            if ability.kind() == AbilityKind::Static
                && about.is_some_and(|slot| declared.contains(&slot))
                && crate::interpret::static_condition_holds(s, t, maker, index, ability)
            {
                sum = add_checked(sum, cost).ok()?;
            }
        }
    }
    Some(sum)
}
