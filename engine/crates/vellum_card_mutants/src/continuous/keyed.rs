//! Neighbours of a rule change that gives spells, or cards in a hand, a keyword cost, or spells a
//! keyword that pays, or lets life pay for mana.

use vellum_card::Governed as G;
use vellum_card::{
    CostKeyword, Filter, Governed, Keywords, ManaColor, ManaCost, Players, RuleChange, Zone,
    ZoneSet,
};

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

/// Other spells cast free once each turn, the zones they are cast from without one of them, and as
/// often as the player likes from the first of them.
pub(super) fn free_once_neighbours(spells: Filter, from: ZoneSet) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::CastFreeOnceEachTurn { spells, from }))
        .collect();
    let zones: Vec<Zone> = [Zone::Hand, Zone::Library, Zone::Exile]
        .into_iter()
        .filter(|&zone| from.contains(zone))
        .collect();
    if zones.len() > 1 {
        out.extend(zones.iter().map(|&zone| {
            let from = from.without(ZoneSet::of(zone));
            let what = G::CastFreeOnceEachTurn { spells, from };
            (format!("not from {zone:?}"), what)
        }));
    }
    out.extend(zones.first().map(|&zone| {
        let every = RuleChange::cast_without_paying(Players::You, spells, Some(zone));
        (format!("each spell from {zone:?}"), every.what)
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
