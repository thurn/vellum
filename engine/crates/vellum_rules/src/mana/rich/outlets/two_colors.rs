//! What an outlet that adds "two mana in any combination of colors" adds to a payment.
//!
//! Implements: none. Counts the mana of outlets that add two chosen colors.

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{ANY_COLOR, GameTable};

use super::super::super::KINDS;
use super::super::super::changes::{self, Product};
use super::{Outlet, OutletProduct, RichSupply};

/// Computes what outlet `o` can add when activated, as [`super::outlet_product`] does for an
/// outlet whose mana is all one kind. An effect that multiplies the mana multiplies each of the
/// two, so the two colors are tried apart where there is one.
pub(super) fn product<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    has_changes: bool,
) -> Result<OutletProduct, Full> {
    if !o.taps_self || !has_changes {
        let mut both = RichSupply::NONE;
        both.add(ANY_COLOR, 2);
        return Ok(OutletProduct {
            most_kinds: ANY_COLOR,
            most_amount: 2,
            fixed: [0; KINDS],
            any_color: 0,
            outcomes: vec![both],
        });
    }
    let signed = |n: u64| i64::try_from(n).map_err(|_| Full::here());
    let changes = changes::matching(s, t, o.slot)?;
    let products = if changes.can_replace() {
        changes.products(2)
    } else {
        vec![Product {
            mana: None,
            multiplier: changes.multiplier,
        }]
    };
    let mut base = RichSupply::NONE;
    for (k, &n) in changes.fixed.iter().enumerate() {
        if n > 0 {
            base.add(1 << k, signed(n)?);
        }
    }
    if changes.any_color > 0 {
        base.add(changes::ANY_COLOR_KINDS, signed(changes.any_color)?);
    }
    let mut found = OutletProduct {
        most_kinds: ANY_COLOR,
        most_amount: 0,
        fixed: std::array::from_fn(|k| changes.fixed[k].saturating_add(changes.if_produced[k])),
        any_color: changes.any_color,
        outcomes: Vec::new(),
    };
    for product in products {
        // The kinds of the two mana, and how much of each.
        let (pairs, each) = if let Some(mana) = product.mana {
            let amount = u64::from(mana.amount).saturating_mul(product.multiplier);
            let kinds = (0..KINDS).filter(|k| mana.colors & (1 << k) != 0);
            (kinds.map(|k| (k, k)).collect::<Vec<_>>(), (amount, 0))
        } else {
            let pairs = (0..5).flat_map(|a| (a..5).map(move |b| (a, b)));
            (pairs.collect(), (product.multiplier, product.multiplier))
        };
        for (a, b) in pairs {
            let mut delta = base;
            let kinds = (1u8 << a) | (1 << b);
            found.most_kinds |= kinds;
            for (k, n) in [(a, each.0), (b, each.1)] {
                if n > 0 {
                    delta.add(1 << k, signed(n)?);
                }
            }
            for k in (0..KINDS).filter(|k| kinds & (1 << k) != 0) {
                if changes.if_produced[k] > 0 {
                    delta.add(1 << k, signed(changes.if_produced[k])?);
                }
            }
            if changes.type_produced > 0 {
                delta.add(kinds, signed(changes.type_produced)?);
            }
            let total = (each.0.saturating_add(each.1)).saturating_add(changes.type_produced);
            found.most_amount = found.most_amount.max(total);
            if !found.outcomes.contains(&delta) {
                found.outcomes.push(delta);
            }
        }
    }
    Ok(found)
}
