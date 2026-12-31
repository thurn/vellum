//! Mutations of per-turn casting limits, limits on untapping, spell costs and activation costs.

use vellum_card::{
    AbilityCost, AbilitySources, Chosen, CostAction, CostPart, CostedAbilities, Filter, Governed,
    ManaCost, Named, SpellCost, Zone,
};

use super::{Neighbours, costs, filters, leak, leak_slice, operands};

/// The neighbour of a ban on casting the spells `named`: the same names stopped from activating. A
/// name chosen as an effect resolves, or taken from an exiled card or from the effect's target, stops casting alone, so its
/// neighbour stops every spell.
pub(super) fn another_named_ban(named: Named) -> (String, Governed) {
    if named != Named::Chosen {
        return ("every spell".to_owned(), Governed::CastSpells(Filter::Any));
    }
    let sources = AbilitySources::Named(named);
    let ban = Governed::ActivateAbilities {
        sources,
        mana_abilities: false,
    };
    ("activate named".to_owned(), ban)
}

/// The neighbours of a ban on the names of permanents: of other permanents, and of basic lands too
/// where it spares them.
pub(super) fn other_permanents_named(
    named: Named,
    ban: fn(Named) -> Governed,
) -> Neighbours<Governed> {
    let (permanents, of): (_, fn(&'static Filter) -> Named) = match named {
        Named::OfPermanent(permanents) => (permanents, Named::OfPermanent),
        Named::NonbasicOfPermanent(permanents) => (permanents, Named::NonbasicOfPermanent),
        Named::Chosen | Named::SpellChosen | Named::ExiledWithThis | Named::FirstTarget => {
            return Vec::new();
        }
    };
    let mut out: Neighbours<_> = (filters(*permanents).into_iter())
        .map(|(name, other)| (format!("named as {name}"), ban(of(leak(other)))))
        .collect();
    if let Named::NonbasicOfPermanent(permanents) = named {
        out.push(("basic too".to_owned(), ban(Named::OfPermanent(permanents))));
    }
    out
}

pub(super) fn spell_cap_neighbours(spells: Filter, limit: u8) -> Neighbours<Governed> {
    let mut out: Neighbours<_> = costs::unsigned(limit)
        .map(|limit| (limit.to_string(), Governed::SpellCap { spells, limit }))
        .collect();
    out.extend(
        filters(spells)
            .into_iter()
            .map(|(name, spells)| (name, Governed::SpellCap { spells, limit })),
    );
    out
}

/// The neighbours of a limit on the spells cast from now on: one more or one fewer.
pub(super) fn more_spells_neighbours(more: u8) -> Neighbours<Governed> {
    costs::unsigned(more)
        .map(|more| (more.to_string(), Governed::MoreSpellsThisTurn(more)))
        .collect()
}

/// The neighbours of a limit on venturing: one more or one fewer venture each turn.
pub(super) fn venture_cap_neighbours(limit: u8) -> Neighbours<Governed> {
    costs::unsigned(limit)
        .map(|limit| (limit.to_string(), Governed::VentureCap(limit)))
        .collect()
}

/// The neighbours of a limit on untapping: one more or one fewer permanent, but never none, which
/// the definition check refuses, and the filter's.
pub(super) fn untap_limit_neighbours(permanents: Filter, limit: u8) -> Neighbours<Governed> {
    let mut out: Neighbours<_> = costs::unsigned(limit)
        .filter(|&limit| limit > 0)
        .map(|limit| {
            (
                limit.to_string(),
                Governed::UntapAtMost { permanents, limit },
            )
        })
        .collect();
    out.extend(
        filters(permanents)
            .into_iter()
            .map(|(name, permanents)| (name, Governed::UntapAtMost { permanents, limit })),
    );
    out
}

/// The neighbours of a change to what spells cost: its number one higher and one lower, or
/// its amount's neighbours, and its filter's. Of a change to only the nth spell, the next one,
/// and every spell.
#[allow(clippy::too_many_lines)] // One arm per kind of change.
pub(super) fn spell_cost_neighbours(
    spells: Filter,
    change: SpellCost,
    nth: Option<u8>,
) -> Neighbours<Governed> {
    let mut out: Neighbours<_> = match change {
        SpellCost::LessBy(amount)
        | SpellCost::LessByForKind(_, amount)
        | SpellCost::LessByItsOwn(amount)
        | SpellCost::NextLessBy(amount)
        | SpellCost::MoreBy(amount)
        | SpellCost::LessManaForEach((_, amount)) => operands::amounts(*amount)
            .into_iter()
            .map(|(name, amount)| {
                let amount = leak(amount);
                let change = by_another(change, amount);
                (
                    name,
                    Governed::SpellCosts {
                        spells,
                        change,
                        nth,
                    },
                )
            })
            .collect(),
        // Another kind of permanent, and {1} less however many there are.
        SpellCost::NextAffinity(permanents) => filters(*permanents)
            .into_iter()
            .map(|(name, permanents)| (name, SpellCost::NextAffinity(leak(permanents))))
            .chain([(
                "one less for any number of permanents".to_owned(),
                SpellCost::NextLessBy(&vellum_card::Amount::Fixed(1)),
            )])
            .map(|(name, change)| {
                (
                    name,
                    Governed::SpellCosts {
                        spells,
                        change,
                        nth,
                    },
                )
            })
            .collect(),
        SpellCost::PartPerSymbol(part, color) => {
            let changed = |change| Governed::SpellCosts {
                spells,
                change,
                nth,
            };
            let mut out: Neighbours<Governed> = vec![(
                "for each symbol of another color".to_owned(),
                changed(SpellCost::PartPerSymbol(part, another_color(color))),
            )];
            out.extend(
                sacrifice_neighbours(part)
                    .map(|(name, part)| (name, changed(SpellCost::PartPerSymbol(part, color)))),
            );
            out
        }
        // Strive's increase for each target beyond the first: one generic mana more or less.
        SpellCost::PerExtraTarget(per) => costs::unsigned(per.generic)
            .map(|generic| {
                let change =
                    SpellCost::PerExtraTarget(leak(vellum_card::ManaCost { generic, ..*per }));
                (
                    format!("per target +{generic}"),
                    Governed::SpellCosts {
                        spells,
                        change,
                        nth,
                    },
                )
            })
            .collect(),
        // Another amount, or another condition of the target's controller.
        SpellCost::LessIfTargetController { amount, condition } => costs::unsigned(amount)
            .filter(|&amount| amount > 0)
            .map(|amount| {
                (
                    amount.to_string(),
                    SpellCost::LessIfTargetController { amount, condition },
                )
            })
            .chain(
                operands::conditions_matching(*condition, &|_| true)
                    .into_iter()
                    .map(|(name, condition)| {
                        let condition = leak(condition);
                        (
                            name,
                            SpellCost::LessIfTargetController { amount, condition },
                        )
                    }),
            )
            .map(|(name, change)| {
                (
                    name,
                    Governed::SpellCosts {
                        spells,
                        change,
                        nth,
                    },
                )
            })
            .collect(),
        // {1} or {2} less, however many opponents there are.
        SpellCost::NextUndaunted => [1, 2]
            .into_iter()
            .map(|less| {
                (
                    format!("{less} less for any number of opponents"),
                    Governed::SpellCosts {
                        spells,
                        change: SpellCost::NextLessBy(leak(vellum_card::Amount::Fixed(less))),
                        nth,
                    },
                )
            })
            .collect(),
        // {1} less, however many cards share its name.
        SpellCost::LessPerSameNameInGraveyard { .. } => vec![(
            "one less for any number of cards".to_owned(),
            Governed::SpellCosts {
                spells,
                change: SpellCost::Less(1),
                nth,
            },
        )],
        // {1} less, whatever colors the spell is.
        SpellCost::LessPerChosenColor => vec![(
            "one less for a spell of any color".to_owned(),
            Governed::SpellCosts {
                spells,
                change: SpellCost::Less(1),
                nth,
            },
        )],
        // {1} less, however many card types they share.
        SpellCost::LessPerSharedCardType(_) => vec![(
            "one less for any number of types".to_owned(),
            Governed::SpellCosts {
                spells,
                change: SpellCost::Less(1),
                nth,
            },
        )],
        // One symbol of each type fewer, and for colored mana alone, the reduction that reduces
        // generic mana too.
        SpellCost::LessMana(less) | SpellCost::LessColoredMana(less) => (0..less.symbols.len())
            .filter(|&i| less.symbols[i] > 0)
            .map(|i| {
                let mut fewer = *less;
                fewer.symbols[i] -= 1;
                let change = if let SpellCost::LessColoredMana(_) = change {
                    SpellCost::LessColoredMana(leak(fewer))
                } else {
                    SpellCost::LessMana(leak(fewer))
                };
                let less = format!("one {:?} less", vellum_card::ManaColor::ALL[i]);
                (less, change)
            })
            .chain(
                matches!(change, SpellCost::LessColoredMana(_))
                    .then(|| ("generic mana too".to_owned(), SpellCost::LessMana(less))),
            )
            .map(|(name, change)| {
                (
                    name,
                    Governed::SpellCosts {
                        spells,
                        change,
                        nth,
                    },
                )
            })
            .collect(),
        // One symbol of each color fewer, and as much generic mana.
        SpellCost::MoreColoredMana(more) => (0..more.symbols.len())
            .filter(|&i| more.symbols[i] > 0)
            .map(|i| {
                let mut fewer = *more;
                fewer.symbols[i] -= 1;
                let name = format!("one {:?} less", vellum_card::ManaColor::ALL[i]);
                (name, SpellCost::MoreColoredMana(leak(fewer)))
            })
            .chain([(
                "generic mana instead".to_owned(),
                SpellCost::More(more.mana_value()),
            )])
            .map(|(name, change)| {
                (
                    name,
                    Governed::SpellCosts {
                        spells,
                        change,
                        nth,
                    },
                )
            })
            .collect(),
        SpellCost::MoreForKind(kind, n) => costs::unsigned(n)
            .map(|n| {
                (
                    n.to_string(),
                    Governed::SpellCosts {
                        spells,
                        change: SpellCost::MoreForKind(kind, n),
                        nth,
                    },
                )
            })
            .collect(),
        SpellCost::LessForKind(kind, n) => costs::unsigned(n)
            .map(|n| {
                (
                    n.to_string(),
                    Governed::SpellCosts {
                        spells,
                        change: SpellCost::LessForKind(kind, n),
                        nth,
                    },
                )
            })
            .collect(),
        // One mana more or less, and off the whole cost of the spell.
        SpellCost::LessForBuyback(n) => costs::unsigned(n)
            .map(|n| (n.to_string(), SpellCost::LessForBuyback(n)))
            .chain([("off any cost".to_owned(), SpellCost::Less(n))])
            .map(|(name, change)| {
                let costs = Governed::SpellCosts {
                    spells,
                    change,
                    nth,
                };
                (name, costs)
            })
            .collect(),
        SpellCost::More(n)
        | SpellCost::MoreOffTurn(n)
        | SpellCost::Less(n)
        | SpellCost::AtLeast(n)
        | SpellCost::Life(n)
        | SpellCost::LifePerTarget(n)
        | SpellCost::LessPerTarget(n)
        | SpellCost::LessPerCreatureTarget(n)
        | SpellCost::MorePerTarget(n) => {
            let build: fn(u8) -> SpellCost = match change {
                SpellCost::More(_) => SpellCost::More,
                SpellCost::MoreOffTurn(_) => SpellCost::MoreOffTurn,
                SpellCost::Less(_) => SpellCost::Less,
                SpellCost::Life(_) => SpellCost::Life,
                SpellCost::LifePerTarget(_) => SpellCost::LifePerTarget,
                SpellCost::LessPerTarget(_) => SpellCost::LessPerTarget,
                SpellCost::LessPerCreatureTarget(_) => SpellCost::LessPerCreatureTarget,
                SpellCost::MorePerTarget(_) => SpellCost::MorePerTarget,
                SpellCost::AtLeast(_)
                | SpellCost::LessForKind(..)
                | SpellCost::LessForBuyback(_)
                | SpellCost::MoreForKind(..)
                | SpellCost::LessBy(_)
                | SpellCost::LessByForKind(..)
                | SpellCost::LessByItsOwn(_)
                | SpellCost::NextLessBy(_)
                | SpellCost::NextUndaunted
                | SpellCost::NextAffinity(_)
                | SpellCost::LessMana(_)
                | SpellCost::LessColoredMana(_)
                | SpellCost::MoreColoredMana(_)
                | SpellCost::LessPerSharedCardType(_)
                | SpellCost::LessPerChosenColor
                | SpellCost::LessManaForEach(_)
                | SpellCost::MoreBy(_)
                | SpellCost::LessIfTargetController { .. }
                | SpellCost::LessPerSameNameInGraveyard { .. }
                | SpellCost::PartPerSymbol(..)
                | SpellCost::PerExtraTarget(_) => SpellCost::AtLeast,
            };
            costs::unsigned(n)
                // The card table refuses a cost of no life.
                .filter(|&n| {
                    n > 0 || !matches!(change, SpellCost::Life(_) | SpellCost::LifePerTarget(_))
                })
                .map(|n| {
                    (
                        n.to_string(),
                        Governed::SpellCosts {
                            spells,
                            change: build(n),
                            nth,
                        },
                    )
                })
                .collect()
        }
    };
    if let SpellCost::MoreOffTurn(n) = change {
        let change = SpellCost::More(n);
        out.push((
            "on every turn".to_owned(),
            Governed::SpellCosts {
                spells,
                change,
                nth,
            },
        ));
    }
    out.extend(filters(spells).into_iter().map(|(name, spells)| {
        (
            name,
            Governed::SpellCosts {
                spells,
                change,
                nth,
            },
        )
    }));
    if let Some(n) = nth {
        for (name, nth) in [
            ("the next one".to_owned(), Some(n.saturating_add(1))),
            ("every one".to_owned(), None),
        ] {
            out.push((
                name,
                Governed::SpellCosts {
                    spells,
                    change,
                    nth,
                },
            ));
        }
    }
    out
}

/// The neighbours of an alternative cost a rule gives spells: its filter's, another zone to cast
/// from, of a cost of mana that cost's and whether it is offered once each turn, of a cost of
/// counters one more and none, of a discard none, and of a rule about only the nth spell, the next one, every one, and
/// whether it is only on the caster's own turn.
pub(super) fn alternative_cost_neighbours(what: Governed) -> Neighbours<Governed> {
    let Governed::AlternativeCost {
        spells,
        from,
        cost,
        parts,
        nth,
        own_turn,
        once_each_turn,
    } = what
    else {
        unreachable!("asked only of an alternative cost");
    };
    let with = |spells, from, nth, own_turn| Governed::AlternativeCost {
        spells,
        from,
        cost,
        parts,
        nth,
        own_turn,
        once_each_turn,
    };
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, with(spells, from, nth, own_turn)))
        .collect();
    let other = if from.is_some() {
        None
    } else {
        Some(Zone::Hand)
    };
    out.push((
        format!("from {other:?}"),
        with(spells, other, nth, own_turn),
    ));
    // A discard is paid with no mana, so no other mana cost may go with it.
    let discards = parts == [CostPart::discard(Filter::SharesColorWithThis)];
    if let Some(cost) = cost
        && !discards
    {
        let changed = |cost, once_each_turn| Governed::AlternativeCost {
            spells,
            from,
            cost: Some(cost),
            parts,
            nth,
            own_turn,
            once_each_turn,
        };
        out.extend(costs::unsigned(cost.generic).map(|generic| {
            let cost = ManaCost { generic, ..cost };
            (format!("generic {generic}"), changed(cost, once_each_turn))
        }));
        if once_each_turn {
            out.push(("as often as they like".to_owned(), changed(cost, false)));
        }
    }
    let paying = |cost, parts| Governed::AlternativeCost {
        spells,
        from,
        cost,
        parts,
        nth,
        own_turn,
        once_each_turn,
    };
    if discards {
        out.push(("for nothing".to_owned(), paying(None, &[])));
    }
    if let &[CostPart::PayCounters(kind, count)] = parts {
        let more = CostPart::PayCounters(kind, count.saturating_add(1));
        out.push((
            "for one counter more".to_owned(),
            paying(cost, leak_slice(vec![more])),
        ));
        out.push(("for nothing".to_owned(), paying(None, &[])));
    }
    if let Some(n) = nth {
        out.push((
            "the next one".to_owned(),
            with(spells, from, Some(n.saturating_add(1)), own_turn),
        ));
        out.push(("every one".to_owned(), with(spells, from, None, own_turn)));
    }
    if own_turn {
        out.push(("on any turn".to_owned(), with(spells, from, nth, false)));
    }
    out
}

/// The neighbours of "[sources'] activated abilities cost {less} less to activate", or more: one
/// less or one more, a floor one lower or higher, whether mana abilities cost less too, and
/// the sources of a filter's neighbours.
#[allow(clippy::too_many_lines, reason = "one list, an entry for each field")]
pub(super) fn ability_cost_neighbours(cost: AbilityCost) -> Neighbours<Governed> {
    // A change is an increase or a reduction, and only a reduction has a floor.
    let raises = cost.more > 0;
    // Ninjutsu, cycling, foretelling and a boast ability are no mana abilities, so whether mana abilities
    // cost less too changes nothing.
    let never_of_mana = matches!(
        cost.only,
        CostedAbilities::Ninjutsu
            | CostedAbilities::Cycling
            | CostedAbilities::FreeCycling
            | CostedAbilities::Foretell
            | CostedAbilities::FirstForetellEachTurn
            | CostedAbilities::Boast
            | CostedAbilities::Loyalty
            | CostedAbilities::PowerUp
            | CostedAbilities::FirstTargetingOwnCreature
    );
    let mut out: Neighbours<Governed> = costs::unsigned(cost.less)
        .filter(|_| !raises)
        .map(|less| (format!("{less} less"), AbilityCost { less, ..cost }))
        .chain(
            costs::unsigned(cost.more)
                .filter(|&more| raises && more > 0)
                .map(|more| (format!("{more} more"), AbilityCost { more, ..cost })),
        )
        .chain(
            costs::unsigned(cost.min_mana)
                .filter(|_| !raises)
                .map(|min_mana| {
                    (
                        format!("at least {min_mana} mana"),
                        AbilityCost { min_mana, ..cost },
                    )
                }),
        )
        .chain(
            (!never_of_mana).then_some((
                if cost.mana_abilities {
                    "not of mana abilities"
                } else {
                    "of mana abilities too"
                }
                .to_owned(),
                AbilityCost {
                    mana_abilities: !cost.mana_abilities,
                    ..cost
                },
            )),
        )
        .chain(
            [
                (CostedAbilities::Any, "of every activated ability"),
                (CostedAbilities::Equip, "of equip abilities alone"),
                (CostedAbilities::Exhaust, "of exhaust abilities alone"),
                (CostedAbilities::Loyalty, "of loyalty abilities alone"),
                (CostedAbilities::PowerUp, "of power-up abilities alone"),
            ]
            .into_iter()
            // Plotting and foretelling are no activated abilities, so a change to its cost is none to theirs.
            .filter(|&(only, _)| {
                only != cost.only
                    && !matches!(
                        cost.only,
                        CostedAbilities::Plot
                            | CostedAbilities::Foretell
                            | CostedAbilities::FirstForetellEachTurn
                    )
                    && (only == CostedAbilities::Any || cost.only == CostedAbilities::Any)
            })
            .map(|(only, name)| (name.to_owned(), AbilityCost { only, ..cost })),
        )
        // The first that targets a creature says itself what is targeted.
        .chain(
            (cost.targeting)
                .filter(|_| cost.only != CostedAbilities::FirstTargetingOwnCreature)
                .map(|_| {
                    (
                        "whatever they target".to_owned(),
                        AbilityCost {
                            targeting: None,
                            ..cost
                        },
                    )
                }),
        )
        // Of every card foretold, not the first alone.
        .chain(
            (cost.only == CostedAbilities::FirstForetellEachTurn).then_some((
                "of each card foretold".to_owned(),
                AbilityCost {
                    only: CostedAbilities::Foretell,
                    ..cost
                },
            )),
        )
        .map(|(name, cost)| (name, Governed::AbilityCosts(cost)))
        .collect();
    // Only the abilities of artifacts are counted for the first of a turn.
    if cost.only == CostedAbilities::FirstEachTurn {
        return out;
    }
    let others = matches!(cost.sources, AbilitySources::Others(_));
    if let AbilitySources::Matching(sources) | AbilitySources::Others(sources) = cost.sources {
        let of = if others {
            AbilitySources::Others
        } else {
            AbilitySources::Matching
        };
        if others {
            let sources = AbilitySources::Matching(sources);
            out.push((
                "of its own abilities too".to_owned(),
                Governed::AbilityCosts(AbilityCost { sources, ..cost }),
            ));
        }
        out.extend(filters(sources).into_iter().map(|(name, sources)| {
            let sources = of(sources);
            (
                name,
                Governed::AbilityCosts(AbilityCost { sources, ..cost }),
            )
        }));
    } else if let AbilitySources::GraveyardMatching(sources) = cost.sources {
        out.extend(graveyard_sources(*sources).map(|(name, sources)| {
            (
                name,
                Governed::AbilityCosts(AbilityCost { sources, ..cost }),
            )
        }));
    }
    out
}

/// The neighbours of a part that takes permanents to sacrifice: the part with another filter.
fn sacrifice_neighbours(
    part: &'static CostPart,
) -> impl Iterator<Item = (String, &'static CostPart)> {
    (part.adds_to_abilities().into_iter()).flat_map(|chosen| {
        filters(chosen.filter).into_iter().map(|(name, filter)| {
            let part = CostPart::Chosen(CostAction::Sacrifice, Chosen { filter, ..*chosen });
            let part: &'static CostPart = leak(part);
            (name, part)
        })
    })
}

/// The next of the five colors.
fn another_color(color: vellum_card::ManaColor) -> vellum_card::ManaColor {
    vellum_card::ManaColor::ALL[(color.index() + 1) % 5]
}

/// The neighbours of the cards of a graveyard whose abilities cost less: the permanents that the
/// same filter accepts, and other cards in the graveyard.
fn graveyard_sources(cards: Filter) -> impl Iterator<Item = (String, AbilitySources)> {
    let of_permanents = ("of permanents".to_owned(), AbilitySources::Matching(cards));
    let of_cards = (filters(cards).into_iter())
        .map(|(name, other)| (name, AbilitySources::GraveyardMatching(leak(other))));
    std::iter::once(of_permanents).chain(of_cards)
}

/// The neighbours of a spell's limit on its own X: those of the amount it names.
pub(super) fn x_limit_neighbours(max: &'static vellum_card::Amount) -> Neighbours<Governed> {
    operands::amounts(*max)
        .into_iter()
        .map(|(name, max)| (name, Governed::SpellXAtMost(leak(max))))
        .collect()
}

/// The neighbours of the amount that a spell's own text says its X is.
pub(super) fn defined_x_neighbours(amount: &'static vellum_card::Amount) -> Neighbours<Governed> {
    operands::amounts(*amount)
        .into_iter()
        .map(|(name, amount)| (name, Governed::SpellXIs(leak(amount))))
        .collect()
}

/// The neighbour of a card that the spells named `by_spell` count under another name: they count it
/// under no name that they look for.
pub(super) fn other_name_neighbours(by_spell: &'static str) -> Neighbours<Governed> {
    let counted_as = "";
    let unread = Governed::CountedAsNamedBySpell {
        counted_as,
        by_spell,
    };
    vec![("counted under no name".to_owned(), unread)]
}

/// The neighbours of what a spell can't target as it is cast: those of the filter it names.
pub(super) fn cast_target_neighbours(refused: Filter) -> Neighbours<Governed> {
    filters(refused)
        .into_iter()
        .map(|(name, refused)| (name, Governed::CantTargetWhenCasting(refused)))
        .collect()
}

/// The neighbours of "[sources'] activated abilities cost {X} less to activate, where X is
/// [`less`]": the amount's, and those of the rest of the change that give it no other number.
pub(super) fn ability_costs_by_neighbours(
    cost: AbilityCost,
    less: &'static vellum_card::Amount,
) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = operands::amounts(*less)
        .into_iter()
        .map(|(name, less)| {
            let less = leak(less);
            (name, Governed::AbilityCostsBy { cost, less })
        })
        .collect();
    out.extend(
        ability_cost_neighbours(cost)
            .into_iter()
            .filter_map(|(name, what)| match what.ability_cost() {
                Some((cost, None)) if cost.less == 0 => {
                    Some((name, Governed::AbilityCostsBy { cost, less }))
                }
                _ => None,
            }),
    );
    out
}

/// The neighbours of a change to what unlocking a door costs: one higher and one lower, and
/// an increase for a reduction or a reduction for an increase.
pub(super) fn unlock_cost_neighbours(change: SpellCost) -> Neighbours<Governed> {
    let (n, of, other): (u8, fn(u8) -> SpellCost, SpellCost) = match change {
        SpellCost::Less(n) => (n, SpellCost::Less, SpellCost::More(n)),
        SpellCost::More(n) => (n, SpellCost::More, SpellCost::Less(n)),
        // The card table refuses any other.
        _ => return Vec::new(),
    };
    costs::unsigned(n)
        .map(|n| (n.to_string(), of(n)))
        .chain([("the other way".to_owned(), other)])
        .map(|(name, change)| (name, Governed::UnlockCosts(change)))
        .collect()
}

/// The same change of an amount, by `amount`.
fn by_another(change: SpellCost, amount: &'static vellum_card::Amount) -> SpellCost {
    if let SpellCost::MoreBy(_) = change {
        SpellCost::MoreBy(amount)
    } else if let SpellCost::NextLessBy(_) = change {
        SpellCost::NextLessBy(amount)
    } else if let SpellCost::LessByForKind(kind, _) = change {
        SpellCost::LessByForKind(kind, amount)
    } else if let SpellCost::LessByItsOwn(_) = change {
        SpellCost::LessByItsOwn(amount)
    } else if let SpellCost::LessManaForEach((mana, _)) = change {
        SpellCost::LessManaForEach(leak((*mana, *amount)))
    } else {
        SpellCost::LessBy(amount)
    }
}

/// The neighbours of a cost part that a rule change adds to activated abilities: the part with
/// another filter, and the abilities of other sources or without mana abilities.
pub(super) fn ability_cost_part_neighbours(
    cost: AbilityCost,
    part: &'static CostPart,
) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = Vec::new();
    out.extend(
        sacrifice_neighbours(part)
            .map(|(name, part)| (name, Governed::AbilityCostPart { cost, part })),
    );
    if let Some(color) = cost.per_symbol() {
        let cost = cost.for_each_symbol(another_color(color));
        out.push((
            "for each symbol of another color".to_owned(),
            Governed::AbilityCostPart { cost, part },
        ));
    }
    if let AbilitySources::Matching(filter) = cost.sources {
        out.extend(filters(filter).into_iter().map(|(name, filter)| {
            let sources = AbilitySources::Matching(filter);
            let cost = AbilityCost { sources, ..cost };
            (name, Governed::AbilityCostPart { cost, part })
        }));
    }
    out
}
