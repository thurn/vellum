// Generated from the card store by `just card header`: notes go below the end marker.
//! Darigaaz Reincarnated {4}{B}{R}{G}
//! Legendary Creature — Dragon, 7/7
//!
//! Flying, trample, haste
//! If Darigaaz would die, instead exile it with three egg counters on it.
//! At the beginning of your upkeep, if this card is exiled with an egg counter on it, remove an egg
//! counter from it. Then if this card has no egg counters on it, return it to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED_WITH_EGG: Condition = Condition::Is(
    Objects::This,
    Filter::All(&[Filter::InZone(Zone::Exile), with_counter(CounterKind::Egg)]),
);

pub static CARD: CardDef = Printed::DarigaazReincarnated
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: vellum_card::Replaced::ThisDies,
            rewrite: Rewrite::ToZoneWithCounters(Zone::Exile, CounterKind::Egg, 3),
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_zones(ZoneSet::of(Zone::Exile))
            .only_if(&EXILED_WITH_EGG)
            .effect(&sequence(&[
                remove_counters(this(), CounterKind::Egg, 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Egg),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ),
                    &return_to_battlefield(this()),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).short_name()])
    .card();
