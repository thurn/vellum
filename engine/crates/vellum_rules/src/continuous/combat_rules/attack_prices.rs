//! What each cost to attack adds to the price of one attacking creature (see [CR 508.1h]): "If any
//! of the chosen creatures require paying costs to attack, or if any optional costs to attack were
//! chosen, the active player determines the total cost to attack."
//!
//! A static ability of a permanent makes a cost while it works. A resolved effect makes one until it
//! ends, as "Until your next turn, creatures can't attack you or planeswalkers you control unless
//! their controller pays {2} for each of those creatures." does, whatever becomes of the permanent
//! whose ability it was. Each permanent and each effect adds its own cost.
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//!
//! Implements: none. Counts for `combat_rules`, its parent module.

use vellum_card::{Governed, ManaCost};

use super::phyrexian::attack_life_of;
use super::{add_checked, attack_cost_of, cost_of_makers, counted_cost, counter_tax};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AttackTarget, Rules, State};
use crate::table::GameTable;

/// The mana that one creature attacking `defending` costs under `in_force`, the costs to attack in
/// force for them, or with `planeswalkers`, attacking a planeswalker they control.
#[cold]
#[inline(never)]
pub(super) fn mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    defending: Seat,
    in_force: Rules,
    planeswalkers: bool,
) -> Result<ManaCost, Full> {
    let made = cost_of_makers(s, t, in_force, |maker, controller, what| {
        // The card table accepts attack costs only for the controller of the ability.
        if controller != defending {
            Ok(ManaCost::NONE)
        } else if let Governed::AttackCostWithPlaneswalkersBy(&amount) = what {
            counted_cost::generic_of(s, t, maker, amount)
        } else if let Governed::AttackCostBy(&amount) = what
            && !planeswalkers
        {
            counted_cost::generic_of(s, t, maker, amount)
        } else {
            Ok(mana_said(what, planeswalkers))
        }
    })?;
    with_effects(s, t, defending, in_force, made, |what| {
        mana_said(what, planeswalkers)
    })
}

/// The mana that `what`, a rule change of the player attacked, says for one creature attacking them,
/// or with `planeswalkers`, attacking a planeswalker they control.
fn mana_said(what: Governed, planeswalkers: bool) -> ManaCost {
    if let Governed::AttackCostWithPlaneswalkers(cost) = what {
        cost
    } else if let Governed::WalkerAttackTax(cost) = what
        && planeswalkers
    {
        ManaCost::generic(cost)
    } else if let Governed::AttackCost(cost) = what
        && !planeswalkers
    {
        cost
    } else {
        ManaCost::NONE
    }
}

/// `made`, with what `cost` says of each resolved effect of `in_force` for `defending`.
#[inline]
pub(super) fn with_effects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    defending: Seat,
    in_force: Rules,
    made: ManaCost,
    cost: impl Fn(Governed) -> ManaCost,
) -> Result<ManaCost, Full> {
    if s.started_rules_for(defending).common(in_force).is_empty() {
        return Ok(made);
    }
    s.started_rules_each(defending, in_force)
        .try_fold(made, |sum, (id, _)| add_checked(sum, cost(t.rule(id).what)))
}

/// Whether a creature attacking `target` costs its controller nothing, in mana or in life, for what
/// it attacks, nor does attacking anything ([`counter_tax::anywhere`]) cost some active player.
pub(crate) fn is_free<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    target: AttackTarget<L>,
) -> Result<bool, Full> {
    Ok(attack_cost_of(s, t, target)?.is_zero()
        && attack_life_of(s, t, target)?.is_zero()
        && (s.active_players()).any(|player| counter_tax::anywhere(s, t, player) == 0))
}
