// Generated from the card store by `just card header`: notes go below the end marker.
//! Inverter of Truth {2}{B}{B}
//! Creature — Eldrazi, 6/6
//!
//! Devoid (This card has no color.)
//! Flying
//! When this creature enters, exile all cards from your library face down, then shuffle all cards
//! from your graveyard into your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InverterOfTruth
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[when_enters(&sequence(&[
        Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
            library_of(&Players::You),
        ))),
        shuffle_into(you(), graveyard_of(&Players::You)),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INVERTER: &str = Card::InverterOfTruth;

    const CAST: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Swamp; 4])
        .hand(P0, &[INVERTER]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("the graveyard becomes the library")
            .library(P0, &[Card::Island, Card::Plains, Card::Mountain])
            .graveyard(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(INVERTER),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Exile, 3),
                ME.has_cards(Zone::Graveyard, 0),
                ME.library_top(&[Card::Forest, Card::Forest]),
                ME.has_cards(Zone::Library, 2),
            ]),
        CAST.titled("an empty graveyard leaves the library empty")
            .library(P0, &[Card::Island, Card::Plains])
            .actions(&[
                ME.casts(INVERTER),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Exile, 2),
                ME.has_cards(Zone::Library, 0),
                ME.controls(INVERTER, 1),
            ]),
        CAST.titled("an empty library is refilled all the same")
            .library(P0, &[])
            .graveyard(P0, &[Card::Forest])
            .actions(&[
                ME.casts(INVERTER),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Exile, 0),
                ME.has_cards(Zone::Graveyard, 0),
                ME.has(Zone::Library, Card::Forest, 1),
            ]),
    ];
}
