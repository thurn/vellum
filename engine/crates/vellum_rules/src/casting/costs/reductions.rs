//! Reductions of a spell's own cost that its caster's choices decide, applied as the total cost
//! is determined.
//!
//! CR 601.2f belongs to the parent module.
//!
//! Implements: none. It applies the reductions that the parent module's rule names.

use vellum_card::{CastingKind, Castings, Condition, Face, Governed, KeyedGrants, SpellCost};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{fit_cost, fit_generic};
use crate::card::ManaCost;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Casting, State};
use crate::table::GameTable;
use vellum_kernel::layout::PaymentCost;

/// The kind of cost that `ability` of a spell's face asks was paid before its cost rule
/// applies, as "This spell costs {2} less to cast if evidence was collected" asks.
pub(crate) fn paid_condition(ability: &vellum_card::Ability) -> Option<CastingKind> {
    match ability.condition() {
        Some(&Condition::Paid(kind)) => Some(kind),
        _ => None,
    }
}

/// The generic mana that `face` takes off its own cost for the costs `costs` its caster chose:
/// "This spell costs {2} less to cast if evidence was collected." The choice comes first
/// (see CR 601.2b) and the reduced total is locked in after it (see CR 601.2f), so nothing has
/// been paid yet, and the condition is read from the choice. The other reductions of a face's
/// own rules skip these ([`paid_condition`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn paid_reduction(
    face: &Face,
    costs: Castings,
    grants: &KeyedGrants,
) -> u64 {
    if costs.is_empty() {
        return 0;
    }
    let kinds = costs.kinds(face, grants);
    let mut less = 0;
    for ability in face.abilities {
        let Some(rule) = ability.rule() else {
            continue;
        };
        if let Governed::SpellCosts {
            change: SpellCost::Less(n),
            ..
        } = rule.what
            && paid_condition(ability).is_some_and(|kind| kinds.contains(kind))
        {
            less += u64::from(n);
        }
    }
    less
}

/// Include replicate's additional cost, and an emerge or harmonize cost's reduction by the mana
/// value or power of the permanent chosen for it ([`crate::casting::reduced`]), and `paid`
/// generic mana off for a cost the caster chose to pay ([`paid_reduction`]), before applying
/// spell cost changes (see CR 601.2f).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn optional_spell_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    x: u64,
    cost: ManaCost<u64>,
    c: &Casting<L>,
    paid: u64,
) -> Result<PaymentCost<L>, Full> {
    let cost = crate::casting::phyrexian::paying_life(cost, c);
    let less = c.activation_reduction.to_u64().saturating_add(paid);
    if c.replicates.is_zero() {
        let cost = rule_change::reduced_spell_cost(s, t, player, spell, face, x, cost, less)?;
        return fit_cost::<L>(cost);
    }

    let cost = crate::casting::replicate::add_cost::<L::Mana>(face, cost, c.replicates.to_u64())?;
    let cost = rule_change::reduced_spell_cost(s, t, player, spell, face, x, cost, less)?;
    let generic = fit_generic::<L>(&cost)?;
    Ok(cost.map_generic(|_| generic))
}
