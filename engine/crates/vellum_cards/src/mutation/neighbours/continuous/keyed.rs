//! Neighbours of a rule change that gives spells, or cards in a hand, a keyword cost, or spells a
//! keyword that pays, or lets life pay for mana.

use vellum_card::Governed as G;
use vellum_card::{CostKeyword, Filter, Governed, Keywords, ManaColor, ManaCost};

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

/// Other spells cast by collecting evidence, and one more or less of it, never none.
pub(super) fn evidence_instead_neighbours(spells: Filter, evidence: u8) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::CollectEvidenceInstead { spells, evidence }))
        .collect();
    out.extend(
        costs::unsigned(evidence)
            .filter(|&evidence| evidence > 0)
            .map(|evidence| {
                let what = G::CollectEvidenceInstead { spells, evidence };
                (format!("evidence {evidence}"), what)
            }),
    );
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

/// A rule that lets life pay for the symbols of a color: each other color.
pub(super) fn life_for_mana_neighbours(color: ManaColor) -> Neighbours<Governed> {
    (ManaColor::ALL[..5].iter())
        .filter(|&&other| other != color)
        .map(|&other| (format!("life for {other:?}"), G::LifeForMana(other)))
        .collect()
}

/// Other spells given emerge.
pub(super) fn granted_emerge_neighbours(spells: Filter) -> Neighbours<Governed> {
    filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::GrantEmerge { spells }))
        .collect()
}
