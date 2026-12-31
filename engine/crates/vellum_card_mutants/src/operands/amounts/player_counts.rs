//! Neighbouring values of commander, life, tally and player-comparison [`Amount`]s.

use vellum_card::{Amount, CounterKind, ManaColor, Players, Span, Tally};

use super::super::super::targets::{Scope, filters_in};
use super::super::super::{Neighbours, costs, leak};
use super::super::chooser;
use super::{amounts, zone_moves};

pub(super) fn other(amount: Amount) -> Option<Neighbours<Amount>> {
    Some(match amount {
        Amount::CommanderCasts(who) => {
            let mut out: Neighbours<Amount> = chooser(who)
                .into_iter()
                .map(|(name, who)| (name, Amount::CommanderCasts(who)))
                .collect();
            out.push(("one, not casts".to_owned(), Amount::Fixed(1)));
            out
        }
        Amount::GreatestCommanderManaValue(who) => {
            let mut out: Neighbours<Amount> = chooser(who)
                .into_iter()
                .map(|(name, who)| (name, Amount::GreatestCommanderManaValue(who)))
                .collect();
            out.push(("one, not commander mana value".to_owned(), Amount::Fixed(1)));
            out
        }
        // Each cast of the player's commanders, not of this one alone.
        Amount::CastsOfCommander(_) => vec![(
            "of either commander".to_owned(),
            Amount::CommanderCasts(Players::You),
        )],
        Amount::StartingLife(who) => vec![(
            "life total, not starting life total".to_owned(),
            Amount::Life(who),
        )],
        Amount::Party(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::Party(who)))
            .collect(),
        Amount::ThoseOf(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::ThoseOf(who)))
            .collect(),
        Amount::ShuffledFor(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::ShuffledFor(who)))
            .collect(),
        Amount::DiscardedThisWayBy(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::DiscardedThisWayBy(who)))
            .collect(),
        Amount::LifePaidThisWayBy(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::LifePaidThisWayBy(who)))
            .collect(),
        Amount::ManaPaidThisWayBy(who) => chooser(who)
            .into_iter()
            .map(|(name, who)| (name, Amount::ManaPaidThisWayBy(who)))
            .collect(),
        Amount::Tally(who, tally, span) => {
            let mut out = Vec::new();
            let span_neighbour = match span {
                Span::ThisTurn => Some(Span::LastTurn),
                Span::LastTurn | Span::SinceYourLastTurn | Span::LastOwnTurn => {
                    Some(Span::ThisTurn)
                }
                Span::ThisGame => None,
            };
            if let Some(other) = span_neighbour.filter(|&other| tally.kept_for(other)) {
                out.push((format!("Span::{other:?}"), Amount::Tally(who, tally, other)));
            }
            let tally_neighbour = match tally {
                Tally::LifeGained => Some(Tally::LifeLost),
                Tally::LifeLost => Some(Tally::LifeGained),
                // Counters of one kind, or of any.
                Tally::CountersPutOnYourPermanents(kind) => {
                    Some(Tally::CountersPutOnYourPermanents(match kind {
                        Some(_) => None,
                        None => Some(vellum_card::CounterKind::PlusOne),
                    }))
                }
                // Combat damage alone.
                Tally::DamageTaken => Some(Tally::CombatDamageTaken),
                // Combat damage too, or damage from any source.
                Tally::NoncombatDamageTaken | Tally::DamageTakenFrom(_) => Some(Tally::DamageTaken),
                // Counters that anyone put on a permanent of the player's.
                Tally::PutCounterOnCreature(kind) => {
                    Some(Tally::CountersPutOnYourPermanents(Some(kind)))
                }
                // Counters put on any player's creatures.
                Tally::PlusOnePlacedOnOwnCreatures => {
                    Some(Tally::PutCounterOnCreature(CounterKind::PlusOne))
                }
                // A land that left, and a spell cast for its mana cost, from anywhere or of
                // any kind, one with no modes included.
                Tally::NonlandsLeft => Some(Tally::PermanentsLeft),
                Tally::SpellsWarped
                | Tally::SpellsCastFromHand
                | Tally::InstantsAndSorceriesCast
                | Tally::SpellsCastMatching(_)
                | Tally::DilemmasFaced
                // How many there were, whatever their card types.
                | Tally::SpellCardTypes
                // How many there were, whatever their mana values.
                | Tally::SpellsCastManaValue
                | Tally::SpellsPaidFrom(_) => Some(Tally::SpellsCast),
                // All of them added up, and of any kind.
                Tally::GreatestCastManaValue(_) => Some(Tally::SpellsCastManaValue),
                // A permanent of another kind.
                Tally::SacrificedMatching(_)
                // How many there were, whatever their card types.
                | Tally::SacrificedTypes => Some(Tally::PermanentsSacrificed),
                // A permanent card that arrived in the graveyard, and one that left it.
                Tally::CardsLeftGraveyard => Some(Tally::Descended),
                // A card whose ability was activated in a graveyard, and one that left it.
                Tally::GraveyardActivations => Some(Tally::CardsLeftGraveyard),
                // A creature that was exiled, or left for any zone, and one that died.
                // For their power, how many there were.
                Tally::PowerDied(_) | Tally::CreaturesExiled | Tally::CreaturesLeft => {
                    Some(Tally::CreaturesDied)
                }
                // A creature declared twice, two that attack one player, and a creature that
                // attacked and dealt no damage.
                Tally::CreaturesAttacked | Tally::OpponentsAttacked => {
                    Some(Tally::AttackersDeclared)
                }
                // A creature that attacked and dealt no damage, to a player or at all.
                Tally::DamageSources | Tally::CombatSourcesToPlayers => Some(Tally::CreaturesAttacked),
                // A creature that is no token, and no token that is no creature.
                Tally::TokensCreated => Some(Tally::CreaturesEntered),
                // A token of any kind.
                Tally::CreatedMatching(_) => Some(Tally::TokensCreated),
                // A card that was exiled from any zone, and a creature that was.
                Tally::CardsPutIntoExile => Some(Tally::CreaturesExiled),
                // Counters of another kind.
                Tally::CountersRemoved(CounterKind::PlusOne) => {
                    Some(Tally::CountersRemoved(CounterKind::Oil))
                }
                Tally::CountersRemoved(_) => Some(Tally::CountersRemoved(CounterKind::PlusOne)),
                // A card discarded for whatever reason.
                Tally::CardsCycled => Some(Tally::CardsDiscarded),
                // A die that came up one lower.
                Tally::RolledValue(n) => Some(Tally::RolledValue(n - 1)),
                // Only the dice that came up 6.
                Tally::DiceRolled => Some(Tally::RolledValue(6)),
                // Every die rolled, whether or not it visited anything.
                Tally::AttractionsVisited => Some(Tally::DiceRolled),
                // A land the player put onto the battlefield, tapped or not.
                Tally::LandsTappedForMana => Some(Tally::LandsEntered),
                // What a player pays beside energy.
                Tally::EnergyPaidOrLost => Some(Tally::ManaSpentOnSpells),
                // The damage of sources of another color.
                Tally::NoncombatDamage(ManaColor::Red) => {
                    Some(Tally::NoncombatDamage(ManaColor::White))
                }
                Tally::NoncombatDamage(_) => Some(Tally::NoncombatDamage(ManaColor::Red)),
                _ => None,
            };
            if let Tally::EnteredMatching(filter) = tally {
                out.extend(filters_in(*filter, Scope::Battlefield).into_iter().map(
                    |(name, filter)| {
                        let tally = Tally::EnteredMatching(leak(filter));
                        (name, Amount::Tally(who, tally, span))
                    },
                ));
            }
            if let Tally::CreatedMatching(filter) = tally {
                out.extend(filters_in(*filter, Scope::Battlefield).into_iter().map(
                    |(name, filter)| {
                        let tally = Tally::CreatedMatching(leak(filter));
                        (name, Amount::Tally(who, tally, span))
                    },
                ));
            }
            if let Tally::DamageTakenFrom(filter) = tally {
                out.extend(filters_in(*filter, Scope::Battlefield).into_iter().map(
                    |(name, filter)| {
                        let tally = Tally::DamageTakenFrom(leak(filter));
                        (name, Amount::Tally(who, tally, span))
                    },
                ));
            }
            if let Tally::SacrificedMatching(filter) = tally {
                out.extend(filters_in(*filter, Scope::Battlefield).into_iter().map(
                    |(name, filter)| {
                        let tally = Tally::SacrificedMatching(leak(filter));
                        (name, Amount::Tally(who, tally, span))
                    },
                ));
            }
            if let Tally::GreatestCastManaValue(filter) = tally {
                out.extend(
                    filters_in(*filter, Scope::Stack)
                        .into_iter()
                        .map(|(name, filter)| {
                            let tally = Tally::GreatestCastManaValue(leak(filter));
                            (name, Amount::Tally(who, tally, span))
                        }),
                );
            }
            if let Tally::PowerDied(filter) = tally {
                out.extend(filters_in(*filter, Scope::Battlefield).into_iter().map(
                    |(name, filter)| {
                        let tally = Tally::PowerDied(leak(filter));
                        (name, Amount::Tally(who, tally, span))
                    },
                ));
            }
            if let Tally::SpellsCastMatching(filter) = tally {
                out.extend(
                    filters_in(*filter, Scope::Stack)
                        .into_iter()
                        .map(|(name, filter)| {
                            let tally = Tally::SpellsCastMatching(leak(filter));
                            (name, Amount::Tally(who, tally, span))
                        }),
                );
            }
            if let Tally::ZoneMoves(moves) = tally {
                out.extend(
                    zone_moves::other(who, moves)
                        .into_iter()
                        .map(|(name, moves)| {
                            (name, Amount::Tally(who, Tally::ZoneMoves(moves), span))
                        }),
                );
            }
            if let Some(other) = tally_neighbour {
                out.push((format!("Tally::{other:?}"), Amount::Tally(who, other, span)));
            }
            out.extend(
                chooser(who)
                    .into_iter()
                    .map(|(name, who)| (name, Amount::Tally(who, tally, span))),
            );
            out
        }
        Amount::Most(who, of) => {
            let mut out: Neighbours<Amount> = chooser(who)
                .into_iter()
                .map(|(name, who)| (name, Amount::Most(who, of)))
                .collect();
            out.extend(
                amounts(*of)
                    .into_iter()
                    .map(|(name, of)| (name, Amount::Most(who, leak(of)))),
            );
            out
        }
        Amount::Fewest(who, of) => {
            let mut out: Neighbours<Amount> = chooser(who)
                .into_iter()
                .map(|(name, who)| (name, Amount::Fewest(who, of)))
                .collect();
            out.extend(
                amounts(*of)
                    .into_iter()
                    .map(|(name, of)| (name, Amount::Fewest(who, leak(of)))),
            );
            out
        }
        Amount::PlayersWithMore(who, of) => {
            let mut out: Neighbours<Amount> = chooser(who)
                .into_iter()
                .map(|(name, who)| (name, Amount::PlayersWithMore(who, of)))
                .collect();
            out.extend(
                amounts(*of)
                    .into_iter()
                    .map(|(name, of)| (name, Amount::PlayersWithMore(who, leak(of)))),
            );
            out
        }
        Amount::PlayersWithAtLeastMore(who, by, of) => {
            let mut out: Neighbours<Amount> = chooser(who)
                .into_iter()
                .map(|(name, who)| (name, Amount::PlayersWithAtLeastMore(who, by, of)))
                .collect();
            out.extend((costs::unsigned(by).filter(|&by| by >= 1)).map(|by| {
                let changed = Amount::PlayersWithAtLeastMore(who, by, of);
                (format!("by {by}"), changed)
            }));
            out.extend(
                amounts(*of)
                    .into_iter()
                    .map(|(name, of)| (name, Amount::PlayersWithAtLeastMore(who, by, leak(of)))),
            );
            out
        }
        _ => return None,
    })
}
