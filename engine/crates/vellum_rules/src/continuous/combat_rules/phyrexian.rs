//! The Phyrexian symbols of a cost to attack, as "Creatures can't attack you or planeswalkers you
//! control unless their controller pays {W/P} for each of those creatures." has (see [CR 508.1h],
//! see [CR 107.4f]): "A Phyrexian mana symbol represents a cost that can be paid either with one
//! mana of its color or by paying 2 life."
//!
//! A [`ManaCost`] counts only a few Phyrexian symbols, and any number of creatures may attack, so
//! the totals of costs to attack ([`super::attack_cost`]) hold these symbols as plain ones of
//! their color, and how many of them life may pay for is counted apart, as a cost of those
//! symbols alone. The generic amount of that second cost is the life that a creature costs outright,
//! as "unless their controller pays 2 life for each of those creatures" says
//! ([`Governed::AttackLifeCost`]), which no mana pays for. A game none of whose cards has either kind
//! of cost counts nothing.
//!
//! [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//!
//! Implements: none. Counts for `combat_rules`, its parent module.

use vellum_card::{Governed, ManaCost};

use super::attack_prices::with_effects;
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

/// Whether some card of the game has a cost to attack that life pays, or may pay part of.
#[inline]
pub(crate) fn attack_life_possible(t: &GameTable) -> bool {
    phyrexian_attack_possible(t)
        || (t.rules_of(RuleKind::AttackCost).iter())
            .any(|id| matches!(t.rule(id).what, Governed::AttackLifeCost { .. }))
}

/// The life in what one creature attacking `defending` costs, or with `planeswalkers`, attacking a
/// planeswalker they control: the Phyrexian symbols, which life may pay, and as the generic amount,
/// the life owed outright.
#[cold]
#[inline(never)]
pub(crate) fn attack_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    defending: Seat,
    planeswalkers: bool,
) -> Result<ManaCost, Full> {
    if !attack_life_possible(t) || (planeswalkers && !planeswalkers_may_cost(t)) {
        return Ok(ManaCost::NONE);
    }
    let in_force = combat_rules_for(s, t, defending).common(t.rules_of(RuleKind::AttackCost));
    let made = cost_of_makers(s, t, in_force, |_, controller, what| {
        Ok(if controller == defending {
            life_said(what, planeswalkers)
        } else {
            ManaCost::NONE
        })
    })?;
    with_effects(s, t, defending, in_force, made, |what| {
        life_said(what, planeswalkers)
    })
}

/// [`attack_life`] of the creature that attacks `target`.
pub(crate) fn attack_life_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    target: AttackTarget<L>,
) -> Result<ManaCost, Full> {
    match target {
        AttackTarget::Player(player) => attack_life(s, t, player, false),
        AttackTarget::Planeswalker(slot) => attack_life(s, t, s.controller(slot), true),
        AttackTarget::Battle(_) | AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => {
            Ok(ManaCost::NONE)
        }
    }
}

/// The life in what `what`, a rule change of the player attacked, says that one creature costs
/// ([`attack_life`]). Costs counted by an amount are generic mana alone.
fn life_said(what: Governed, planeswalkers: bool) -> ManaCost {
    if let Governed::AttackCostWithPlaneswalkers(cost) = what {
        phyrexian_part(cost)
    } else if let Governed::AttackCost(cost) = what
        && !planeswalkers
    {
        phyrexian_part(cost)
    } else if let Governed::AttackLifeCost { life, .. } = what {
        ManaCost::generic(life)
    } else {
        ManaCost::NONE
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
