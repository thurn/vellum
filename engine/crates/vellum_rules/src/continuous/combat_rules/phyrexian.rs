//! The Phyrexian symbols of a cost to attack, as "Creatures can't attack you or planeswalkers you
//! control unless their controller pays {W/P} for each of those creatures." has (see [CR 508.1h],
//! see [CR 107.4f]): "A Phyrexian mana symbol represents a cost that can be paid either with one
//! mana of its color or by paying 2 life."
//!
//! A [`ManaCost`] counts only a few Phyrexian symbols, and any number of creatures may attack, so
//! the totals of costs to attack ([`super::attack_cost`]) hold these symbols as plain ones of
//! their color, and how many of them life may pay for is counted apart, as a cost of those
//! symbols alone. A game none of whose cards has such a cost counts nothing.
//!
//! [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//!
//! Implements: none. Counts for `combat_rules`, its parent module.

use vellum_card::{Governed, ManaCost};

use super::{combat_rules_for, cost_of_makers, planeswalkers_may_cost};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::GameTable;

/// Whether some card of the game has a cost to attack with a Phyrexian symbol.
#[inline]
pub(crate) fn phyrexian_attack_possible(t: &GameTable) -> bool {
    t.rules_of(RuleKind::AttackCost).iter().any(|id| {
        matches!(
            t.rule(id).what,
            Governed::AttackCost(cost) | Governed::AttackCostWithPlaneswalkers(cost)
                if cost.phyrexian() > 0
        )
    })
}

/// The Phyrexian symbols of what one creature attacking `defending` costs, or with
/// `planeswalkers`, attacking a planeswalker they control.
#[cold]
#[inline(never)]
pub(crate) fn attack_life_symbols<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    defending: Seat,
    planeswalkers: bool,
) -> Result<ManaCost, Full> {
    if !phyrexian_attack_possible(t) || (planeswalkers && !planeswalkers_may_cost(t)) {
        return Ok(ManaCost::NONE);
    }
    let in_force = combat_rules_for(s, t, defending).common(t.rules_of(RuleKind::AttackCost));
    cost_of_makers(s, t, in_force, |_, controller, what| {
        // Costs counted by an amount are generic alone.
        Ok(
            if controller == defending
                && let Governed::AttackCostWithPlaneswalkers(cost) = what
            {
                phyrexian_part(cost)
            } else if controller == defending
                && !planeswalkers
                && let Governed::AttackCost(cost) = what
            {
                phyrexian_part(cost)
            } else {
                ManaCost::NONE
            },
        )
    })
}

/// [`attack_life_symbols`] of the creature that attacks `target`.
pub(crate) fn attack_life_symbols_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    target: AttackTarget<L>,
) -> Result<ManaCost, Full> {
    match target {
        AttackTarget::Player(player) => attack_life_symbols(s, t, player, false),
        AttackTarget::Planeswalker(slot) => attack_life_symbols(s, t, s.controller(slot), true),
        AttackTarget::Battle(_) | AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => {
            Ok(ManaCost::NONE)
        }
    }
}

/// The Phyrexian symbols of `cost` alone, each as a symbol of its color.
fn phyrexian_part(cost: ManaCost) -> ManaCost {
    let mut part = ManaCost::NONE;
    if let Some(color) = cost.phyrexian_color() {
        part.symbols[color] = cost.phyrexian();
    }
    part
}
