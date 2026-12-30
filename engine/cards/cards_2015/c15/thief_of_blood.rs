// Generated from the card store by `just card header`: notes go below the end marker.
//! Thief of Blood {4}{B}{B}
//! Creature — Vampire, 1/1
//!
//! Flying
//! As this creature enters, remove all counters from all permanents. This creature enters with a
//! +1/+1 counter on it for each counter removed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThiefOfBlood
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::remove_every_counter_as_enters(1, &Filter::Any),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIEF: &str = Card::ThiefOfBlood;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Thief of Blood takes the counters of every kind from every permanent")
            .hand(P0, &[THIEF])
            .battlefield(P0, &[Card::Swamp; 6])
            .permanents(
                P0,
                &[Permanent::new(Prop::Flier).counters(CounterKind::PlusOne, 2)],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::GreenCreature).counters(CounterKind::MinusOne, 1),
                    Permanent::new(Prop::Planeswalker).counters(CounterKind::Loyalty, 3),
                ],
            )
            .actions(&[
                ME.casts(THIEF),
                Resolve,
                ME.counters(THIEF, CounterKind::PlusOne, 6),
                ME.pt(THIEF, 7, 7),
                ME.counters(Prop::Flier, CounterKind::PlusOne, 0),
                THEM.counters(Prop::GreenCreature, CounterKind::MinusOne, 0),
                THEM.has(Zone::Graveyard, Prop::Planeswalker, 1),
            ]),
        // The counters are gone before the first priority: nothing waits on the stack.
        Scenario::new("a second Thief of Blood takes the counters of the first")
            .hand(P0, &[THIEF])
            .battlefield(P0, &[Card::Swamp; 6])
            .permanents(
                P1,
                &[Permanent::new(THIEF).counters(CounterKind::PlusOne, 4)],
            )
            .actions(&[
                ME.casts(THIEF),
                Resolve,
                stack(0),
                ME.pt(THIEF, 5, 5),
                THEM.pt(THIEF, 1, 1),
            ]),
        Scenario::new("Thief of Blood enters as a 1/1 when no permanent has a counter")
            .hand(P0, &[THIEF])
            .battlefield(P0, &[Card::Swamp; 6])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[ME.casts(THIEF), Resolve, ME.pt(THIEF, 1, 1)]),
    ];
}
