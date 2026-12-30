//! Combat damage of attackers that a player other than their controller assigns
//! ([`Assigns::DividedByYou`]): Defensive Formation.
//!
//! Implements: none. The combat damage module declares the rules of assigning it.

use vellum_card::{Assigns, Governed};
use vellum_kernel::Number as _;

use super::{assigned, assigns_now, over_planeswalkers};
use crate::combat::blockers_of;
use crate::continuous::combat_rules::any_rule_in_force;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// The rule changes of the game that say who assigns an attacker's combat damage. One test while no
/// card of the game changes how creatures assign it.
#[inline]
fn rules(t: &GameTable) -> Rules {
    (t.rules_of(RuleKind::AssignsCombatDamage).iter())
        .filter(|&id| {
            matches!(
                t.rule(id).what,
                Governed::AssignsCombatDamage {
                    by: Assigns::DividedByYou,
                    ..
                }
            )
        })
        .fold(Rules::NONE, Rules::with)
}

/// The player who assigns the combat damage of the attacker in `source` in place of its controller,
/// if an ability says one does: the controller of that ability. They also choose for an attacker that
/// nothing blocks, where it has another way to assign its damage ([`super::freely`]).
#[inline]
pub(super) fn assigner<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
) -> Option<Seat> {
    let rules = rules(t);
    if rules.is_empty() {
        return None;
    }
    in_force(s, t, source, rules)
}

#[cold]
#[inline(never)]
fn in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: L::Slot,
    rules: Rules,
) -> Option<Seat> {
    if !s.object(source).is_attacking() {
        return None;
    }
    let mut player = None;
    any_rule_in_force(s, t, source, rules, &mut |_, (_, you), _| {
        player = Some(you);
        true
    });
    player
}

/// Whether this step deals the damage of an attacker that another player assigns, in which its
/// controller's own ways to assign it don't serve: several creatures block it, or the one that does
/// takes what would trample over it.
#[inline]
pub(super) fn affects_damage<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let rules = rules(t);
    !rules.is_empty() && any_affected(s, t, rules)
}

#[cold]
#[inline(never)]
fn any_affected<L: Layout>(s: &State<L>, t: &GameTable, rules: Rules) -> bool {
    s.battlefield().iter().any(|&slot| {
        assigns_now(s, slot)
            && !assigned(s, t, slot).is_zero()
            && match blockers_of(s, slot).count() {
                0 => false,
                1 => over_planeswalkers::tramples(s, t, slot),
                _ => true,
            }
            && in_force(s, t, slot, rules).is_some()
    })
}
