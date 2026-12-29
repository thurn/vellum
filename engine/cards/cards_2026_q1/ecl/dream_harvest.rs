// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Harvest {5}{U/B}{U/B}
//! Sorcery
//!
//! Each opponent exiles cards from the top of their library until they have exiled cards with total
//! mana value 5 or greater this way. Until end of turn, you may cast cards exiled this way without
//! paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamHarvest
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::ExileThroughValue {
            players: each_opponent(),
            threshold: 5,
        }),
        permit_cast(
            you(),
            Objects::ExiledThisWay,
            Duration::EndOfTurn,
            CastTerms::FREE,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARVEST: &str = Card::DreamHarvest;
    const BEARS: &str = Card::GrizzlyBears;
    const COLOSSUS: &str = Card::DarksteelColossus;
    const LANDS: &[&str] = &[
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("lands add nothing and the overshoot card is exiled and castable")
            .interaction(&[COLOSSUS])
            .battlefield(P0, LANDS)
            .hand(P0, &[HARVEST])
            .library(P1, &[Card::Forest, BEARS, COLOSSUS, Card::Swamp])
            .actions(&[
                ME.casts(HARVEST),
                Resolve,
                THEM.has(Zone::Exile, Card::Forest, 1),
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.has(Zone::Exile, COLOSSUS, 1),
                THEM.has(Zone::Library, Card::Swamp, 1),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("exhausting the opponent library still permits casting exiled cards")
            .battlefield(P0, LANDS)
            .hand(P0, &[HARVEST])
            .library(P1, &[Card::Forest, BEARS])
            .actions(&[
                ME.casts(HARVEST),
                Resolve,
                THEM.has_cards(Zone::Library, 0),
                THEM.has(Zone::Exile, Card::Forest, 1),
                THEM.has(Zone::Exile, BEARS, 1),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
    ];
}
