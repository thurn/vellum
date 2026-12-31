//! Neighbours of a rule change that gives spells, or cards in a hand, a keyword cost, or spells a
//! keyword that pays, or lets life pay for mana.

use vellum_card::Governed as G;
use vellum_card::{
    CostKeyword, Filter, FirstKeyword, Governed, Keywords, ManaColor, ManaCost, Players,
    RuleChange, Zone, ZoneSet,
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

/// Other spells given conspire from the same zones, and the same spells given it from anywhere.
pub(super) fn zoned_conspire_neighbours(spells: Filter, from: ZoneSet) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::GrantConspireFrom { spells, from }))
        .collect();
    out.push(("cast from anywhere".to_owned(), G::GrantConspire(spells)));
    out
}

/// Other spells cast for life equal to mana value once each turn, or cast free once each turn.
pub(super) fn life_once_neighbours(spells: Filter, from: ZoneSet) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::LifeForManaValueOnce { spells, from }))
        .collect();
    if from == ZoneSet::ALL {
        out.push((
            "only from hand".to_owned(),
            G::LifeForManaValueOnce {
                spells,
                from: ZoneSet::HAND,
            },
        ));
    } else {
        out.push((
            "from any zone".to_owned(),
            G::LifeForManaValueOnce {
                spells,
                from: ZoneSet::ALL,
            },
        ));
    }
    let free_zones = if from == ZoneSet::ALL {
        ZoneSet::HAND
    } else {
        from
    };
    out.push((
        "without paying life".to_owned(),
        G::CastFreeOnceEachTurn {
            spells,
            from: free_zones,
        },
    ));
    out
}

/// Other cards in a graveyard given the keyword, one generic mana more or less, and casting them for
/// their own costs.
pub(super) fn graveyard_keyed_neighbours(what: Governed) -> Neighbours<Governed> {
    let G::GraveyardKeyed {
        cards,
        keyword,
        cost,
    } = what
    else {
        unreachable!("a keyword given to cards in a graveyard");
    };
    let with = |cards, cost| G::GraveyardKeyed {
        cards,
        keyword,
        cost,
    };
    let mut out: Neighbours<Governed> = filters(cards)
        .into_iter()
        .map(|(name, cards)| (name, with(cards, cost)))
        .collect();
    out.extend(costs::unsigned(cost.generic).map(|generic| {
        let cost = ManaCost { generic, ..cost };
        (format!("generic {generic}"), with(cards, cost))
    }));
    let own_costs = G::CastFromGraveyard {
        spells: cards,
        parts: &[],
        enters_with: None,
    };
    out.push(("for their own costs".to_owned(), own_costs));
    out
}

/// The neighbours of a change that gives cards warp or spells evoke.
pub(super) fn given_cost_neighbours(what: Governed) -> Neighbours<Governed> {
    if let G::GrantWarp { cards, cost } = what {
        grant_warp_neighbours(cards, cost)
    } else if let G::GrantEvoke { filter, from, cost } = what {
        grant_evoke_neighbours(filter, from, cost)
    } else {
        unreachable!("the caller gives one of these")
    }
}

/// Other spells given evoke, the spells cast from another zone, and one generic mana more or less.
fn grant_evoke_neighbours(
    filter: Filter,
    from: vellum_card::Zone,
    cost: ManaCost,
) -> Neighbours<Governed> {
    use vellum_card::Zone;
    let mut out: Neighbours<Governed> = filters(filter)
        .into_iter()
        .map(|(name, filter)| (name, G::GrantEvoke { filter, from, cost }))
        .collect();
    let other = if from == Zone::Hand {
        Zone::Exile
    } else {
        Zone::Hand
    };
    let elsewhere = G::GrantEvoke {
        filter,
        from: other,
        cost,
    };
    out.push((format!("cast from {other:?}"), elsewhere));
    out.extend(costs::unsigned(cost.generic).map(|generic| {
        let cost = ManaCost { generic, ..cost };
        let what = G::GrantEvoke { filter, from, cost };
        (format!("generic {generic}"), what)
    }));
    out
}

/// Other cards given warp, and one generic mana more or less.
fn grant_warp_neighbours(cards: Filter, cost: ManaCost) -> Neighbours<Governed> {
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
pub(super) fn evidence_neighbours(spells: Filter, evidence: u8) -> Neighbours<Governed> {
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

/// The neighbours of `what`, a rule about paying life: for each other color, of other spells, one
/// life more, or no payment of life at all where cards pay for it or some costs can't.
pub(super) fn life_neighbours(what: Governed) -> Neighbours<Governed> {
    let others = |color: ManaColor| {
        (ManaColor::ALL[..5].iter().copied())
            .filter(move |&other| other != color)
            .map(|other| (format!("life for {other:?}"), other))
    };
    if let G::SpendOnlyAs { color } = what {
        others(color)
            .map(|(name, color)| (name, G::SpendOnlyAs { color }))
            .collect()
    } else if let G::SpendColorAsColor { from, to } = what {
        // Mana of another color in either place. Mana spent as its own color is no permission.
        let paying = (others(from))
            .filter(|&(_, other)| other != to)
            .map(|(_, from)| (format!("spend {from:?}"), G::SpendColorAsColor { from, to }));
        let paid = (others(to))
            .filter(|&(_, other)| other != from)
            .map(|(_, to)| {
                (
                    format!("spend as {to:?}"),
                    G::SpendColorAsColor { from, to },
                )
            });
        paying.chain(paid).collect()
    } else if let G::LifeForMana(color) = what {
        (others(color))
            .map(|(name, other)| (name, G::LifeForMana(other)))
            .collect()
    } else if let G::PayLifeForMana { life, color } = what {
        let more = life.saturating_add(1);
        std::iter::once((
            format!("{more} life"),
            G::PayLifeForMana { life: more, color },
        ))
        .chain((others(color)).map(|(name, color)| (name, G::PayLifeForMana { life, color })))
        .collect()
    } else if let G::LifeForLess { spells, color } = what {
        let spells_of = filters(spells)
            .into_iter()
            .map(|(name, spells)| (name, G::LifeForLess { spells, color }));
        (others(color))
            .map(|(name, color)| (name, G::LifeForLess { spells, color }))
            .chain(spells_of)
            .collect()
    } else if let G::ManaAbilitiesCostLife { of, life } = what {
        let life = life.saturating_add(1);
        vec![(
            format!("{life} life"),
            G::ManaAbilitiesCostLife { of, life },
        )]
    } else {
        vec![(
            "can't pay life".to_owned(),
            G::Player(vellum_card::PlayerRules::LIFE_CANT_CHANGE),
        )]
    }
}

/// Other spells given emerge.
pub(super) fn granted_emerge_neighbours(spells: Filter) -> Neighbours<Governed> {
    filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::GrantEmerge { spells }))
        .collect()
}

/// Other spells given replicate, a replicate cost of one generic mana more or less, and one equal to
/// the spell's mana cost.
pub(super) fn written_replicate_neighbours(
    spells: Filter,
    cost: vellum_card::ManaCost,
) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::GrantReplicateCost { spells, cost }))
        .collect();
    out.extend(crate::costs::unsigned(cost.generic).filter_map(|generic| {
        let cost = vellum_card::ManaCost { generic, ..cost };
        (!cost.is_empty()).then(|| {
            (
                format!("replicate with {generic} generic mana"),
                G::GrantReplicateCost { spells, cost },
            )
        })
    }));
    out.push((
        "replicate for the mana cost".to_owned(),
        G::GrantReplicate(spells),
    ));
    out
}

/// Other spells given offspring and an offspring cost of one generic mana more or less.
pub(super) fn granted_offspring_neighbours(
    spells: Filter,
    cost: vellum_card::ManaCost,
) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::GrantOffspring { spells, cost }))
        .collect();
    out.extend(crate::costs::unsigned(cost.generic).map(|generic| {
        let cost = vellum_card::ManaCost { generic, ..cost };
        (
            format!("offspring with {generic} generic mana"),
            G::GrantOffspring { spells, cost },
        )
    }));
    out
}

/// Other spells given sticker kicker and a cost of one generic mana more or less.
pub(super) fn granted_sticker_kicker_neighbours(
    spells: Filter,
    cost: vellum_card::ManaCost,
) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::GrantStickerKicker { spells, cost }))
        .collect();
    out.extend(crate::costs::unsigned(cost.generic).map(|generic| {
        let cost = vellum_card::ManaCost { generic, ..cost };
        (
            format!("sticker kicker with {generic} generic mana"),
            G::GrantStickerKicker { spells, cost },
        )
    }));
    out
}

/// Other spells given casualty, and a casualty one more or less.
pub(super) fn granted_casualty_neighbours(spells: Filter, minimum: u8) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, G::GrantCasualty { spells, minimum }))
        .collect();
    let most = u8::try_from(vellum_card::cost::CASUALTY_PARTS.len()).expect("a few numbers");
    out.extend(
        [minimum.saturating_sub(1), minimum + 1]
            .into_iter()
            .filter(|n| (1..=most).contains(n))
            .map(|minimum| {
                (
                    format!("casualty {minimum}"),
                    G::GrantCasualty { spells, minimum },
                )
            }),
    );
    out
}

/// Other first spells given the keyword, the neighbours of the keyword itself, and the keyword given
/// to every matching spell rather than to the first of each turn.
pub(super) fn first_cast_keyword_neighbours(
    spells: Filter,
    keyword: FirstKeyword,
) -> Neighbours<Governed> {
    let (every, of_every) = match keyword {
        // No rule gives assist to every matching spell.
        FirstKeyword::Assist => {
            return (filters(spells).into_iter())
                .map(|(name, spells)| (name, G::GrantFirstCastKeyword { spells, keyword }))
                .collect();
        }
        FirstKeyword::Payment(keyword) => (
            G::GrantPayment { spells, keyword },
            granted_payment_neighbours(spells, keyword),
        ),
        FirstKeyword::Casualty(minimum) => (
            G::GrantCasualty { spells, minimum },
            granted_casualty_neighbours(spells, minimum),
        ),
    };
    let mut out: Neighbours<Governed> = (of_every.into_iter())
        .map(|(name, what)| {
            let first = if let Some((spells, keyword)) = what.given_payment() {
                (spells, FirstKeyword::Payment(keyword))
            } else if let Some((spells, minimum)) = what.given_casualty() {
                (spells, FirstKeyword::Casualty(minimum))
            } else {
                unreachable!("a neighbour that gives the same kind of keyword");
            };
            let (spells, keyword) = first;
            (name, G::GrantFirstCastKeyword { spells, keyword })
        })
        .collect();
    out.push(("every matching spell".to_owned(), every));
    out
}
