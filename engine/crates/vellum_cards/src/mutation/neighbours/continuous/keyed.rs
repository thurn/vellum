//! Neighbours of a rule change that gives spells a keyword cost, or a keyword that pays.

use vellum_card::Governed as G;
use vellum_card::{CostKeyword, Filter, Governed, Keywords, ManaCost};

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

/// Other spells given the keyword, and the other keywords that pay with objects.
pub(super) fn granted_payment_neighbours(
    spells: Filter,
    keyword: Keywords,
) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::GrantPayment { spells, keyword }))
        .collect();
    let keywords = [
        ("delve", Keywords::DELVE),
        ("convoke", Keywords::CONVOKE),
        ("improvise", Keywords::IMPROVISE),
    ];
    out.extend(
        (keywords.into_iter())
            .filter(|&(_, other)| other != keyword)
            .map(|(name, keyword)| (name.to_owned(), G::GrantPayment { spells, keyword })),
    );
    out
}
