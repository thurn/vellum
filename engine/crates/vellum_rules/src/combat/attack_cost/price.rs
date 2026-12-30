//! Which of several costs to attack is the easiest to pay.
//!
//! Implements: none. The parent module declares what attacking costs.

use vellum_card::{Hybrid, ManaCost};

/// What one creature attacking a target costs: the mana, and the life in it ([`super::Summed::Life`]).
pub(super) type Price = (ManaCost, ManaCost);

/// Of `costs`, none of them zero, the one that is no harder to pay than any other: no more of each
/// color and no greater mana value or life, so that whatever pays another pays it. `None` where none
/// is (as of {W} and {U}), or where one has Phyrexian, hybrid or {X} symbols.
pub(super) fn easiest(costs: &[Price]) -> Option<Price> {
    let plain = |(mana, life): &Price| {
        mana.x == 0 && mana.hybrid == Hybrid::NONE && life.symbol_count() == 0
    };
    let no_harder = |(a, life): &Price, (b, more): &Price| {
        life.generic <= more.generic
            && a.mana_value() <= b.mana_value()
            && a.symbols.iter().zip(b.symbols).all(|(&x, y)| x <= y)
    };
    if let [only] = costs {
        return Some(*only);
    }
    if !costs.iter().all(plain) {
        return None;
    }
    (costs.iter())
        .find(|a| costs.iter().all(|b| no_harder(a, b)))
        .copied()
}
