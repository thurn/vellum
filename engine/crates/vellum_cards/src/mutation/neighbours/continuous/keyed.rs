//! Neighbours of a rule change that gives spells, or cards in a hand, a keyword cost.

use vellum_card::Governed as G;
use vellum_card::{CostKeyword, Filter, Governed, ManaCost};

use super::super::{Neighbours, costs};
use super::filters;

/// Other spells given the cost, and one generic mana more or less.
pub(super) fn keyed_cost_neighbours(
    spells: Filter,
    keyword: CostKeyword,
    cost: ManaCost,
) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| {
            let what = G::KeyedCost {
                spells,
                keyword,
                cost,
            };
            (name, what)
        })
        .collect();
    out.extend(costs::unsigned(cost.generic).map(|generic| {
        let what = G::KeyedCost {
            spells,
            keyword,
            cost: ManaCost { generic, ..cost },
        };
        (format!("generic {generic}"), what)
    }));
    out
}

/// Other cards given warp, and one generic mana more or less.
pub(super) fn grant_warp_neighbours(cards: Filter, cost: ManaCost) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(cards)
        .into_iter()
        .map(|(name, cards)| (name, G::GrantWarp { cards, cost }))
        .collect();
    out.extend(costs::unsigned(cost.generic).map(|generic| {
        let cost = ManaCost { generic, ..cost };
        (format!("generic {generic}"), G::GrantWarp { cards, cost })
    }));
    out
}
