//! Reductions of a spell's own cost that its caster's choices decide, applied as the total cost
//! is determined.
//!
//! CR 601.2f belongs to the parent module.
//!
//! Implements: none. It applies the reductions that the parent module's rule names.

use vellum_card::{Castings, Face};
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

/// Include replicate's additional cost, and an emerge, harmonize or offering cost's reduction by
/// the mana value, power or mana cost of the permanent chosen for it ([`crate::casting::reduced`]), before applying
/// spell cost changes (see CR 601.2f). `less` is what targets not chosen yet would take off.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn optional_spell_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
    cost: ManaCost<u64>,
    c: &Casting<L>,
    less: u64,
) -> Result<PaymentCost<L>, Full> {
    let cost = crate::casting::phyrexian::paying_life(cost, c);
    let cost = crate::casting::pay_more_for_counters::add_cost(s, t, spell, cost);
    let cost = crate::casting::given_replicate::add_cost(s, t, spell, face, x, cost)?;
    let cost = crate::casting::repeated::add_cost(s, t, spell, face, cost)?;
    let less = crate::casting::reduced::chosen_less(s, t, spell, face, costs, c).and(less);
    if c.replicates.is_zero() {
        let cost =
            rule_change::reduced_spell_cost(s, t, player, spell, face, costs, x, cost, &less)?;
        return fit_cost::<L>(cost);
    }

    let cost = crate::casting::replicate::add_cost::<L::Mana>(face, cost, c.replicates.to_u64())?;
    let removed = c.replicates.to_u64();
    let less = less.and(crate::casting::counters_for_less::taken_off(face, removed));
    let costs = crate::casting::replicate::announced(t, face, costs);
    let cost = rule_change::reduced_spell_cost(s, t, player, spell, face, costs, x, cost, &less)?;
    let generic = fit_generic::<L>(&cost)?;
    Ok(cost.map_generic(|_| generic))
}
