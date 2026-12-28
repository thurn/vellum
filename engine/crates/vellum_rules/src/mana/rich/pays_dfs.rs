//! Whether some order of priced mana abilities pays a cost.
//!
//! Implements: none. Searches the orders of activations for the payability check of `mana::rich`.

use vellum_card::mana::SymbolCount;

use crate::card::ManaCost;
use crate::fixed::Full;
use crate::layout::{Layout, Table as _};

use super::super::Taps;
use super::converted::Asked;
use super::{
    Extra, RichSupply, Searched, add_units, each_least_units_payment, exchanges, searched_units,
    unlimited,
};

/// Whether some order of activations of `extras` beyond those `used` pays `cost` from `pool` and
/// `restricted`, within `budget`.
pub(super) fn pays_dfs<L: Layout>(
    pool: &RichSupply,
    restricted: &RichSupply,
    used: Taps<L>,
    extras: &[Extra<L>],
    budget: unlimited::Budget,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    seen: &mut Searched,
) -> Result<bool, Full> {
    if add_units(pool, restricted).pays(cost) {
        return Ok(true);
    }
    if !seen.insert((
        used.as_slice().to_vec(),
        budget,
        searched_units(pool, restricted),
    )) {
        return Ok(false);
    }
    for (i, extra) in extras.iter().enumerate() {
        if used[i] >= extra.count {
            continue;
        }
        let mut next_used = used.clone();
        next_used[i] += 1;
        let exchanges = exchanges(extra);
        for act in extra.activations.iter().filter(|act| !act.fewer) {
            if !act.price.is_zero() && !pool.pays(act.price) {
                continue;
            }
            if act.x > 0 && !Asked::of(extras, cost).uses(act) {
                continue;
            }
            let left = budget.less(act.toll, act.damage, exchanges);
            let left = left.and_then(|b| b.exhausting(act.exhaust)?.starting(act.first));
            let Some(budget) = left else {
                continue;
            };
            let exhausted = each_least_units_payment(pool, act.price, &mut |left| {
                act.each_units_split(&left, restricted, &mut |next_pool, next_restricted| {
                    Ok(!pays_dfs(
                        &next_pool,
                        &next_restricted,
                        next_used.clone(),
                        extras,
                        budget,
                        cost,
                        seen,
                    )?)
                })
            })?;
            if !exhausted {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
