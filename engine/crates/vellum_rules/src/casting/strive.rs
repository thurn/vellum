//! Strive's cost increase ([`SpellCost::PerExtraTarget`]): "This spell costs {2}{U} more to
//! cast for each target beyond the first.", and the most targets a spell may announce, which
//! is never a number whose total cost its caster can't pay (`divide::target_count_decision`
//! asks the number).
//!
//! Implements: none. Strive is an ability word with no rules meaning (see CR 207.2c).
//!
//! The total cost is the parent module's (see CR 601.2f): "The total cost is the mana cost or
//! alternative cost (as determined in rule 601.2b), plus all additional costs and cost
//! increases, and minus all cost reductions." The increase is added to whatever the spell's
//! mana cost or alternative cost is, so a spell cast without paying its mana cost still pays
//! it, and a copy, which is not cast, pays nothing. Its mana value is its mana cost's, which
//! the increase never changes (see CR 202.3).

use crate::card::{Face, ManaCost};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Casting, StackEntry, StackItem, State, Zone};
use crate::table::GameTable;
use vellum_card::{Governed, SpellCost};

use super::costs::{Payability, total_cost_with};

/// The increase for each target beyond the first that `face`'s own strive ability makes, if it
/// has one: a static ability that works on the stack (the load check keeps
/// [`SpellCost::PerExtraTarget`] to one).
fn increase(face: &Face) -> Option<&'static ManaCost> {
    face.abilities.iter().find_map(|ability| {
        if !ability.zones().contains(Zone::Stack) {
            return None;
        }
        if let Governed::SpellCosts {
            change: SpellCost::PerExtraTarget(cost),
            ..
        } = ability.rule()?.what
        {
            Some(cost)
        } else {
            None
        }
    })
}

/// Whether `face` has a strive ability.
pub(super) fn strives(face: &Face) -> bool {
    increase(face).is_some()
}

/// `cost` with the increase of `face`'s strive ability for each of the spell's `targets`
/// beyond the first, colored symbols and all, as [`super::costs::add_mode_costs`] adds a
/// mode's cost.
#[inline]
pub(super) fn add_costs(face: &Face, targets: usize, cost: ManaCost<u64>) -> ManaCost<u64> {
    let Some(per) = increase(face) else {
        return cost;
    };
    (1..targets).fold(cost, |cost, _| {
        cost.map_generic(|_| 0u8)
            .plus(*per)
            .map_generic(|generic| cost.generic.saturating_add(u64::from(generic)))
    })
}

/// The most targets, from `least` to `most`, a strive spell may announce: the largest number
/// whose total cost its caster can pay (see CR 601.2f), or `most` for a spell with no strive
/// ability. The least is always offered: a spell can't be cast with fewer.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the spell being cast"
)]
pub(super) fn payable_most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    least: u8,
    most: u8,
) -> Result<u8, Full> {
    let StackItem::Spell { card, face, .. } = entry.item else {
        return Ok(most);
    };
    if increase(t.def(card).face(face)).is_none() {
        return Ok(most);
    }
    let payability = Payability::of(s, t, entry);
    for n in (least + 1..=most).rev() {
        let cost = total_cost_with(s, t, entry, c, n)?;
        if payability.covers(s, t, c, entry, cost)? {
            return Ok(n);
        }
    }
    Ok(least)
}
