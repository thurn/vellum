// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidewalker {2}{U}
//! Creature — Elemental, */*
//!
//! This creature enters with a time counter on it for each Island you control.
//! Vanishing (At the beginning of your upkeep, remove a time counter from this creature. When the
//! last is removed, sacrifice it.)
//! Tidewalker's power and toughness are each equal to the number of time counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TIME: Amount = Amount::Counters(Objects::This, CounterKind::Time);

pub static CARD: CardDef = Printed::Tidewalker
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Time,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
        )),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&TIME, &TIME)],
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(3).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Enters with time counters for Islands and dies when the last is removed")
            .battlefield(P0, &[Card::Island, Card::Island, Card::Plains])
            .hand(P0, &[Card::Tidewalker])
            .library(P0, &[Card::Plains; 6])
            .library(P1, &[Card::Plains; 6])
            .actions(&[
                ME.casts(Card::Tidewalker),
                Resolve,
                ME.controls(Card::Tidewalker, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(5, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, Card::Tidewalker, 1),
            ]),
        Scenario::new("Enters as 0/0 with no Islands and dies immediately")
            .interaction(&[Card::BirdsOfParadise])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::BirdsOfParadise])
            .hand(P0, &[Card::Tidewalker])
            .actions(&[
                ME.casts(Card::Tidewalker),
                Resolve,
                ME.has(Zone::Graveyard, Card::Tidewalker, 1),
            ]),
        Scenario::new(
            "Vanishing sacrifices it when a toughness boost keeps it alive at zero counters",
        )
        .interaction(&[Card::GloriousAnthem])
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Plains,
                Card::Plains,
                Card::GloriousAnthem,
            ],
        )
        .hand(P0, &[Card::Tidewalker])
        .actions(&[
            ME.casts(Card::Tidewalker),
            Resolve,
            ME.controls(Card::Tidewalker, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.has(Zone::Graveyard, Card::Tidewalker, 1),
        ]),
    ];
}
