//! Neighbouring values of [`Amount`]s.

use vellum_card::{
    Amount, DividedTotal, Filter, Objects, PaidAmount, Players, Quality, Subtype, Types, Zone,
};

mod symbols;

use super::super::targets::{Scope, filters_in};
use super::super::{Neighbours, costs, here, leak};
use super::mana::{read_of, unspent_of};
use super::{
    chooser, conditions_matching, objects, other_counters, other_objects, other_player_counters,
};

mod devoured;
mod difference;
mod player_counts;
mod stats;
mod stickers;
mod this_way;
mod zone_moves;

/// An amount one higher and one lower, or with one inner operand changed while preserving the
/// surrounding formula.
pub(in super::super) fn amounts(amount: Amount) -> Neighbours<Amount> {
    here("Amount", &amount, other_amounts(amount))
}

/// [`amounts`], keeping and counting only candidates that satisfy `valid`.
pub(in super::super) fn amounts_matching(
    amount: Amount,
    valid: &dyn Fn(Amount) -> bool,
) -> Neighbours<Amount> {
    let mut found: Neighbours<Amount> = other_amounts(amount)
        .into_iter()
        .filter(|(_, changed)| valid(*changed))
        .collect();
    if found.is_empty()
        && matches!(
            amount,
            Amount::Power(_) | Amount::Toughness(_) | Amount::ManaValue(_)
        )
    {
        let fallback = Amount::Plus(1, leak(amount));
        if valid(fallback) {
            found.push((format!("{amount:?} + 1"), fallback));
        }
    }
    here("Amount", &amount, found)
}

/// [`objects`] for a counted set: switches a zone's player via [`chooser`] (`You` to
/// `EachOpponent`) so an empty opposing zone does not make `EachPlayer` tie with `You`.
fn counted_objects(which: Objects) -> Neighbours<Objects> {
    match which {
        Objects::InZoneOf {
            zone,
            players: who,
            filter,
        } => {
            let same = zone != Zone::Battlefield
                && matches!(
                    who,
                    Players::OwnerOf(Objects::This) | Players::ControllerOf(Objects::This)
                );
            let others = if same {
                here("Players", who, Vec::new())
            } else if zone == Zone::Battlefield && *who == Players::DefendingPlayer {
                super::alternative(*who, Players::You)
            } else {
                chooser(*who)
            };
            let mut out: Neighbours<Objects> = others
                .into_iter()
                .map(|(name, p)| {
                    (
                        name,
                        Objects::InZoneOf {
                            zone,
                            players: leak(p),
                            filter,
                        },
                    )
                })
                .collect();
            out.extend(filters_in(filter, Scope::for_zone(zone)).into_iter().map(
                |(name, filter)| {
                    (
                        name,
                        Objects::InZoneOf {
                            zone,
                            players: who,
                            filter,
                        },
                    )
                },
            ));
            here("Objects", &which, out)
        }
        Objects::CardsIn {
            players: who,
            zones,
        } => {
            let out: Neighbours<Objects> = chooser(*who)
                .into_iter()
                .map(|(name, p)| {
                    (
                        name,
                        Objects::CardsIn {
                            players: leak(p),
                            zones,
                        },
                    )
                })
                .collect();
            here("Objects", &which, out)
        }
        _ => {
            let mut out = other_objects(which);
            if out.is_empty() {
                out.push((
                    "all creatures".to_owned(),
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    },
                ));
            }
            here("Objects", &which, out)
        }
    }
}

/// [`amounts`], recording no site for `amount` itself (inner operands still record their own).
pub(in super::super) fn other_amounts(amount: Amount) -> Neighbours<Amount> {
    match amount {
        Amount::Fixed(n) => {
            // "Any number" is `u8::MAX`. It has no neighbours: a game with 254 copies of one card
            // to find cannot be played, so one lower would be a mutant no scenario can kill.
            if n == u8::MAX {
                return Vec::new();
            }
            let mut out = vec![(format!("Amount::Fixed({})", n + 1), Amount::Fixed(n + 1))];
            if n > 0 {
                out.push((format!("Amount::Fixed({})", n - 1), Amount::Fixed(n - 1)));
            }
            out
        }
        Amount::DamageTakenThisTurnFrom(victim, from) => damage_taken_from(victim, from),
        Amount::Times(n, of) => {
            let mut out = vec![(format!("times {}", n + 1), Amount::Times(n + 1, of))];
            if n > 1 {
                out.push((format!("times {}", n - 1), Amount::Times(n - 1, of)));
            }
            out.extend(
                amounts(*of)
                    .into_iter()
                    .map(|(name, of)| (name, Amount::Times(n, leak(of)))),
            );
            out
        }
        Amount::Plus(n, of) => {
            let mut out = vec![(format!("plus {}", n + 1), Amount::Plus(n + 1, of))];
            if n > 0 {
                out.push((format!("plus {}", n - 1), Amount::Plus(n - 1, of)));
            }
            out.extend(
                amounts(*of)
                    .into_iter()
                    .map(|(name, of)| (name, Amount::Plus(n, leak(of)))),
            );
            out
        }
        Amount::Sum(a, b) => {
            let mut out = vec![
                ("only the first".to_owned(), *a),
                ("only the second".to_owned(), *b),
            ];
            out.extend((amounts(*a).into_iter()).map(|(name, a)| (name, Amount::Sum(leak(a), b))));
            out.extend((amounts(*b).into_iter()).map(|(name, b)| (name, Amount::Sum(a, leak(b)))));
            out
        }
        Amount::Difference(from, less) => difference::less(from, less),
        // Without the division, the whole is dealt to each.
        Amount::Quotient(of, _) => vec![("not divided".to_owned(), *of)],
        Amount::AbsoluteDifference(a, b) => difference::apart(a, b),
        Amount::Half { of, round_up } => {
            let mut out = vec![(
                if round_up { "round down" } else { "round up" }.to_owned(),
                Amount::Half {
                    of,
                    round_up: !round_up,
                },
            )];
            out.extend(amounts(*of).into_iter().map(|(name, of)| {
                (
                    name,
                    Amount::Half {
                        of: leak(of),
                        round_up,
                    },
                )
            }));
            out
        }
        Amount::Fraction {
            of,
            divisor,
            round_up,
        } => {
            let fraction = |of, round_up| Amount::Fraction {
                of,
                divisor,
                round_up,
            };
            let mut out = vec![(
                if round_up { "round down" } else { "round up" }.to_owned(),
                fraction(of, !round_up),
            )];
            let inner = amounts(*of).into_iter();
            out.extend(inner.map(|(name, of)| (name, fraction(leak(of), round_up))));
            out
        }
        Amount::AtMost(most, of) => {
            let mut out: Neighbours<Amount> = costs::unsigned(most)
                .map(|n| (format!("at most {n}"), Amount::AtMost(n, of)))
                .collect();
            out.push(("no maximum".to_owned(), *of));
            out.extend(
                amounts(*of)
                    .into_iter()
                    .map(|(name, of)| (name, Amount::AtMost(most, leak(of)))),
            );
            out
        }
        Amount::DividedBy { of, by } => {
            let mut out: Neighbours<Amount> = costs::unsigned(by)
                .filter(|&v| v > 0)
                .map(|v| (format!("divided by {v}"), Amount::DividedBy { of, by: v }))
                .collect();
            out.extend(
                amounts(*of)
                    .into_iter()
                    .map(|(name, of)| (name, Amount::DividedBy { of: leak(of), by })),
            );
            out
        }
        Amount::Count(which) => counted_objects(*which)
            .into_iter()
            .map(|(name, which)| (name, Amount::Count(leak(which))))
            .collect(),
        // Every kind counted, against +1/+1 counters alone.
        Amount::AllCounters(which) => {
            let kind = vellum_card::CounterKind::PlusOne;
            let mut out: Neighbours<Amount> =
                vec![(format!("{kind:?} alone"), Amount::Counters(*which, kind))];
            out.extend(
                counted_objects(*which)
                    .into_iter()
                    .map(|(name, which)| (name, Amount::AllCounters(leak(which)))),
            );
            out
        }
        Amount::Counters(which, kind) => {
            let mut out: Neighbours<Amount> = other_counters(kind)
                .into_iter()
                .map(|(name, kind)| (name, Amount::Counters(which, kind)))
                .collect();
            out.extend(
                objects(which)
                    .into_iter()
                    .map(|(name, which)| (name, Amount::Counters(which, kind))),
            );
            out
        }
        Amount::PlayerCounters(who, kind) => {
            let mut out: Neighbours<Amount> = other_player_counters(kind)
                .into_iter()
                .map(|(name, kind)| (name, Amount::PlayerCounters(who, kind)))
                .collect();
            out.extend(
                chooser(who)
                    .into_iter()
                    .map(|(name, who)| (name, Amount::PlayerCounters(who, kind))),
            );
            out
        }
        Amount::Power(which) => {
            let mut out: Neighbours<Amount> = objects(which)
                .into_iter()
                .map(|(name, which)| (name, Amount::Power(which)))
                .collect();
            if out.is_empty() {
                out.push(("power + 1".to_owned(), Amount::Plus(1, leak(amount))));
            }
            out
        }
        // The power it has, which counters and other changes have raised.
        Amount::BasePower(which) => vec![("power".to_owned(), Amount::Power(which))],
        Amount::OfEach(of) => amounts(*of)
            .into_iter()
            .map(|(name, of)| (name, Amount::OfEach(leak(of))))
            .collect(),
        // Counted as the spell resolves, not as it was cast.
        Amount::AsCast(of) => std::iter::once(("counted later".to_owned(), *of))
            .chain((amounts(*of).into_iter()).map(|(name, of)| (name, Amount::AsCast(leak(of)))))
            .collect(),
        Amount::Toughness(which) => {
            let mut out: Neighbours<Amount> = objects(which)
                .into_iter()
                .map(|(name, which)| (name, Amount::Toughness(which)))
                .collect();
            if out.is_empty() {
                out.push(("toughness + 1".to_owned(), Amount::Plus(1, leak(amount))));
            }
            out
        }
        Amount::ManaValue(which) => {
            let mut out: Neighbours<Amount> = objects(which)
                .into_iter()
                .map(|(name, which)| (name, Amount::ManaValue(which)))
                .collect();
            if out.is_empty() {
                out.push(("mana value + 1".to_owned(), Amount::Plus(1, leak(amount))));
            }
            out
        }
        Amount::ColorsOf(which) | Amount::ChosenColorsOf(which) => objects(which)
            .into_iter()
            .map(|(name, which)| (name, Amount::ColorsOf(which)))
            .collect(),
        Amount::ManaSymbols { objects, colors } => symbols::neighbours(objects, colors),
        Amount::TotalToxic(which) => objects(which)
            .into_iter()
            .map(|(name, which)| (name, Amount::TotalToxic(which)))
            .collect(),
        Amount::StickerTotal { on, toughness } => stickers::total(*on, toughness),
        Amount::NotedTypes(_) => vec![("one, not noted types".to_owned(), Amount::Fixed(1))],
        Amount::CreatureTypesOf(which) => {
            let mut out: Neighbours<Amount> = objects(which)
                .into_iter()
                .map(|(name, which)| (name, Amount::CreatureTypesOf(which)))
                .collect();
            out.push(("one, not creature types".to_owned(), Amount::Fixed(1)));
            out
        }
        Amount::TypeWordCount(which) => {
            let mut out: Neighbours<Amount> = objects(which)
                .into_iter()
                .map(|(name, which)| (name, Amount::TypeWordCount(which)))
                .collect();
            let creature = Amount::CreatureTypesOf(which);
            out.push(("creature types only".to_owned(), creature));
            out
        }
        Amount::GenericInCost(which) => vec![
            (
                "that spell's mana value".to_owned(),
                Amount::ManaValue(which),
            ),
            ("X alone".to_owned(), Amount::TriggeringX),
        ],
        // Another count of the same stickers.
        Amount::NameStickers { on, metric } => {
            use vellum_card::NameMetric;
            let others: &[NameMetric] = match metric {
                NameMetric::UniqueVowels => &[NameMetric::Letter(b'A'), NameMetric::Count],
                NameMetric::Letter(b'E') => &[NameMetric::Letter(b'A')],
                NameMetric::Letter(_) => &[NameMetric::Letter(b'E'), NameMetric::UniqueVowels],
                NameMetric::BeginsChosen | NameMetric::AtLeast(_) | NameMetric::AtMost(_) => {
                    &[NameMetric::Count]
                }
                NameMetric::Count => &[NameMetric::UniqueVowels],
            };
            (others.iter())
                .map(|&metric| (format!("{metric:?}"), Amount::NameStickers { on, metric }))
                .collect()
        }
        Amount::Devoured(which) => objects(which)
            .into_iter()
            .map(|(name, which)| (name, Amount::Devoured(which)))
            .collect(),
        Amount::DestroyedMatching(filter) => this_way::destroyed(*filter),
        Amount::SacrificedMatching(filter) => this_way::sacrificed(*filter),
        Amount::PowerExiledMatching(filter) => this_way::power_exiled(*filter),
        Amount::DevouredMatching(which, filter) => devoured::matching(which, *filter),
        // Once, however often it has mutated, or for however many colors.
        Amount::TimesMutated(_) | Amount::IdentityColors(_) => {
            vec![("one".to_owned(), Amount::Fixed(1))]
        }
        Amount::Paid(PaidAmount::ManaSpent(which)) => objects(which)
            .into_iter()
            .map(|(name, which)| (name, Amount::Paid(PaidAmount::ManaSpent(which))))
            .collect(),
        // Neither another object nor every mana spent passes for mana from the one subtype.
        Amount::Paid(PaidAmount::ManaSpentFrom { objects: of, from }) => {
            let other = if from == Subtype::Desert {
                Subtype::Cave
            } else {
                Subtype::Desert
            };
            vec![
                (
                    format!("mana from {}", other.name()),
                    Amount::Paid(PaidAmount::ManaSpentFrom {
                        objects: of,
                        from: other,
                    }),
                ),
                ("one, not mana spent".to_owned(), Amount::Fixed(1)),
                (
                    "mana from any source".to_owned(),
                    Amount::Paid(PaidAmount::ManaSpent(of)),
                ),
            ]
        }
        // Neither another subtype nor a fixed number passes for the mana counted.
        Amount::Paid(PaidAmount::ActivationManaFrom(from)) => {
            let other = if from == Subtype::Clue {
                Subtype::Treasure
            } else {
                Subtype::Clue
            };
            vec![
                (
                    format!("mana from {}", other.name()),
                    Amount::Paid(PaidAmount::ActivationManaFrom(other)),
                ),
                ("one, not mana spent".to_owned(), Amount::Fixed(1)),
            ]
        }
        Amount::Paid(PaidAmount::ManaSpentFromType { objects: of, from }) => {
            let other = if from == Types::LAND {
                Types::CREATURE
            } else {
                Types::LAND
            };
            vec![
                (
                    "mana from another card type".to_owned(),
                    Amount::Paid(PaidAmount::ManaSpentFromType {
                        objects: of,
                        from: other,
                    }),
                ),
                ("one, not mana spent".to_owned(), Amount::Fixed(1)),
                (
                    "mana from any source".to_owned(),
                    Amount::Paid(PaidAmount::ManaSpent(of)),
                ),
            ]
        }
        Amount::Paid(PaidAmount::SnowManaSpent | PaidAmount::UpkeepManaSpent(_)) => vec![
            ("one, not mana spent".to_owned(), Amount::Fixed(1)),
            (
                "mana from any source".to_owned(),
                Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
            ),
        ],
        Amount::Distinct(quality, which) => {
            let mut out = match quality {
                Quality::Power => vec![("count, not powers".to_owned(), Amount::Count(which))],
                Quality::Name => vec![("count, not names".to_owned(), Amount::Count(which))],
                Quality::BasicLandType => vec![(
                    "card types, not basic land types".to_owned(),
                    Amount::Distinct(Quality::CardType, which),
                )],
                Quality::CreatureType => {
                    vec![("count, not creature types".to_owned(), Amount::Count(which))]
                }
                Quality::PlaneswalkerType => vec![(
                    "count, not planeswalker types".to_owned(),
                    Amount::Count(which),
                )],
                Quality::CounterKind => vec![(
                    "count, not kinds of counters".to_owned(),
                    Amount::Count(which),
                )],
                Quality::ManaValue => {
                    vec![("count, not mana values".to_owned(), Amount::Count(which))]
                }
                Quality::ManaCost => vec![
                    ("count, not mana costs".to_owned(), Amount::Count(which)),
                    (
                        "mana values, not mana costs".to_owned(),
                        Amount::Distinct(Quality::ManaValue, which),
                    ),
                ],
                Quality::ColorPair => vec![
                    ("count, not color pairs".to_owned(), Amount::Count(which)),
                    (
                        "colors, not color pairs".to_owned(),
                        Amount::Distinct(Quality::Color, which),
                    ),
                ],
                Quality::PermanentType => vec![(
                    "card types, not permanent types".to_owned(),
                    Amount::Distinct(Quality::CardType, which),
                )],
                Quality::CardType | Quality::Color => Vec::new(),
                Quality::Controller => {
                    vec![("count, not controllers".to_owned(), Amount::Count(which))]
                }
            };
            out.extend(
                counted_objects(*which)
                    .into_iter()
                    .map(|(name, which)| (name, Amount::Distinct(quality, leak(which)))),
            );
            out
        }
        Amount::Greatest(stat, which) => stats::among(stat, which, Amount::Greatest),
        Amount::Least(stat, which) => stats::among(stat, which, Amount::Least),
        Amount::GreatestSharingCreatureType(which) => {
            let mut out = vec![("count, not sharing a type".to_owned(), Amount::Count(which))];
            out.extend(
                counted_objects(*which)
                    .into_iter()
                    .map(|(name, which)| (name, Amount::GreatestSharingCreatureType(leak(which)))),
            );
            out
        }
        // How many objects there are, or each way of counting others.
        Amount::AbilitiesAmong(listed, which) => {
            let mut out = vec![("count, not abilities".to_owned(), Amount::Count(which))];
            out.extend(
                counted_objects(*which)
                    .into_iter()
                    .map(|(name, which)| (name, Amount::AbilitiesAmong(listed, leak(which)))),
            );
            out
        }
        // Each Room counted once, against each of its unlocked doors.
        Amount::UnlockedDoors(which) => {
            let mut out = vec![("count, not doors".to_owned(), Amount::Count(which))];
            out.extend(
                counted_objects(*which)
                    .into_iter()
                    .map(|(name, which)| (name, Amount::UnlockedDoors(leak(which)))),
            );
            out
        }
        Amount::UnspentMana(who) => read_of(who, Amount::UnspentMana),
        Amount::UnspentManaOf(who, color) => unspent_of(who, color),
        Amount::Life(who) => read_of(who, Amount::Life),
        Amount::Devotion { players, colors } => symbols::devotion(players, colors),
        Amount::PlayerCount(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::PlayerCount(who)))
            .collect(),
        Amount::CompletedDungeonsDistinct(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::CompletedDungeonsDistinct(who)))
            .collect(),
        Amount::Speed(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::Speed(who)))
            .collect(),
        Amount::NotedLifeTotal(_) => {
            vec![("current life total".to_owned(), Amount::Life(Players::You))]
        }
        Amount::Paid(PaidAmount::EntryLifePaid(_)) => {
            vec![("fixed 1".to_owned(), Amount::Fixed(1))]
        }
        other if let Some(neighbours) = player_counts::other(other) => neighbours,
        Amount::PlayersWho(who, cond) => {
            let mut out: Neighbours<Amount> = chooser(who)
                .into_iter()
                .map(|(name, who)| (name, Amount::PlayersWho(who, cond)))
                .collect();
            out.extend(
                conditions_matching(*cond, &|_| true)
                    .into_iter()
                    .map(|(name, cond)| (name, Amount::PlayersWho(who, leak(cond)))),
            );
            out
        }
        Amount::If {
            condition,
            then,
            otherwise,
        } => {
            let mut out: Neighbours<Amount> = conditions_matching(*condition, &|_| true)
                .into_iter()
                .map(|(name, condition)| {
                    (
                        name,
                        Amount::If {
                            condition: leak(condition),
                            then,
                            otherwise,
                        },
                    )
                })
                .collect();
            out.extend(amounts(*then).into_iter().map(|(name, then)| {
                (
                    name,
                    Amount::If {
                        condition,
                        then: leak(then),
                        otherwise,
                    },
                )
            }));
            out.extend(amounts(*otherwise).into_iter().map(|(name, otherwise)| {
                (
                    name,
                    Amount::If {
                        condition,
                        then,
                        otherwise: leak(otherwise),
                    },
                )
            }));
            out
        }
        Amount::TimesResolvedThisTurn
        | Amount::ThatMany
        | Amount::Paid(
            PaidAmount::CountersPaid
            | PaidAmount::TotalPowerPaid
            | PaidAmount::SacrificedForSpell
            | PaidAmount::EmergeToughness
            | PaidAmount::TimesPaid(_)
            | PaidAmount::TimesKicked
            | PaidAmount::TimesKickedOf(_)
            | PaidAmount::CrewersThisTurn
            | PaidAmount::CrewPaymentCount,
        )
        | Amount::KeptOnTop
        | Amount::DistinctDieResults
        | Amount::ChosenBefore
        | Amount::NontokensExiledThisWay
        | Amount::CountersPutThisWay
        | Amount::GreatestMovedManaValue
        | Amount::Votes(_)
        | Amount::VotesReceived
        | Amount::DestroyedThisWay
        | Amount::ManaValueDestroyed
        | Amount::NotedOnSpell(_)
        | Amount::DamageTakenThisTurn(_)
        | Amount::TimesRegeneratedThisTurn(_)
        | Amount::DamageTakenFromThisTurn { .. }
        | Amount::DamageBySourceThisTurn(_)
        | Amount::AttacksThisTurn(_)
        | Amount::GreatestExiledThisTurn(_)
        | Amount::LargestStoredResultGroup(_)
        | Amount::DamageDealtByThisToPlayerThisTurn(_)
        | Amount::PlayersAttacked
        | Amount::PlayersLost
        | Amount::RemovedFromDraft(_)
        | Amount::HighestNotedInDraft(_) => {
            vec![(format!("{amount:?} + 1"), Amount::Plus(1, leak(amount)))]
        }
        // The damage dealt, not only the part past lethal damage.
        Amount::ExcessDamage(_) => vec![
            ("damage, not excess damage".to_owned(), Amount::ThatMany),
            (
                "excess damage + 1".to_owned(),
                Amount::Plus(1, leak(amount)),
            ),
        ],
        Amount::X => vec![("X + 1".to_owned(), Amount::Plus(1, &Amount::X))],
        Amount::TwoToTheX => vec![
            ("2^X + 1".to_owned(), Amount::Plus(1, &Amount::TwoToTheX)),
            ("twice X".to_owned(), Amount::Times(2, &Amount::X)),
        ],
        Amount::TriggeringX => vec![
            ("X + 1".to_owned(), Amount::Plus(1, &Amount::TriggeringX)),
            (
                "that spell's mana value".to_owned(),
                Amount::ManaValue(Objects::TriggeredOn),
            ),
        ],
        Amount::TriggeringTargets => vec![
            (
                "targets + 1".to_owned(),
                Amount::Plus(1, &Amount::TriggeringTargets),
            ),
            (
                "that spell's mana value".to_owned(),
                Amount::ManaValue(Objects::TriggeredOn),
            ),
        ],
        Amount::PermanentAndSpellColorsThisTurn => vec![(
            "colors of permanents alone".to_owned(),
            Amount::Distinct(
                vellum_card::Quality::Color,
                &Objects::All {
                    zone: vellum_card::Zone::Battlefield,
                    filter: Filter::Whose(&Players::You),
                },
            ),
        )],
        Amount::Carried => vec![("carried + 1".to_owned(), Amount::Plus(1, &Amount::Carried))],
        Amount::DieResult => vec![
            ("one, not the die's result".to_owned(), Amount::Fixed(1)),
            (
                "the result + 1".to_owned(),
                Amount::Plus(1, &Amount::DieResult),
            ),
        ],
        Amount::SpellsCastBefore => vec![(
            "spells cast before + 1".to_owned(),
            Amount::Plus(1, &Amount::SpellsCastBefore),
        )],
        // Every player's spells of every kind.
        Amount::YourInstantsAndSorceriesCastBefore => vec![(
            "every spell cast before".to_owned(),
            Amount::SpellsCastBefore,
        )],
        // The spells of the ability's controller alone, and spells of every kind.
        Amount::InstantsAndSorceriesCastBefore => vec![
            (
                "your instants and sorceries cast before".to_owned(),
                Amount::YourInstantsAndSorceriesCastBefore,
            ),
            (
                "every spell cast before".to_owned(),
                Amount::SpellsCastBefore,
            ),
        ],
        Amount::GreatestDamageThisTurn => vec![(
            "greatest damage + 1".to_owned(),
            Amount::Plus(1, &Amount::GreatestDamageThisTurn),
        )],
        // One of the permanents that entered, not all of them, and one mana already spent.
        Amount::Paid(PaidAmount::ManaSpentOnEntrants) => vec![
            (
                "mana spent on one of them".to_owned(),
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
            ),
            (
                "mana spent on them + 1".to_owned(),
                Amount::Plus(1, &Amount::Paid(PaidAmount::ManaSpentOnEntrants)),
            ),
        ],
        Amount::WereAttached(&filter) => filters_in(filter, Scope::Battlefield)
            .into_iter()
            .map(|(name, filter)| (name, Amount::WereAttached(leak(filter))))
            .collect(),
        Amount::ModesChosen => vec![("one mode".to_owned(), Amount::Fixed(1))],
        Amount::ChosenNumber => vec![("fixed 1".to_owned(), Amount::Fixed(1))],
        Amount::Divided {
            spec,
            total: DividedTotal::Fixed(n),
        } => costs::unsigned(n)
            .filter(|&v| v >= 1)
            .map(|v| {
                (
                    format!("divided {v}"),
                    Amount::Divided {
                        spec,
                        total: DividedTotal::Fixed(v),
                    },
                )
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Damage from every source, and from others that the filter nearly accepts.
fn damage_taken_from(
    victim: &'static vellum_card::Objects,
    sources: &'static Filter,
) -> Neighbours<Amount> {
    let any = Amount::DamageTakenThisTurn(victim);
    let mut near = vec![("damage from any source".to_owned(), any)];
    near.extend(
        filters_in(*sources, Scope::Battlefield)
            .into_iter()
            .map(|(name, sources)| {
                let taken = Amount::DamageTakenThisTurnFrom(victim, leak(sources));
                (name, taken)
            }),
    );
    near
}
