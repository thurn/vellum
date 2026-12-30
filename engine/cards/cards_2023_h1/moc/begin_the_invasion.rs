// Generated from the card store by `just card header`: notes go below the end marker.
//! Begin the Invasion {X}{W}{U}{B}{R}{G}
//! Sorcery
//!
//! Search your library for up to X battle cards with different names, put them onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeginTheInvasion
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::Types(Types::BATTLE),
        count: Amount::X,
        found: Found::DifferentNamesOntoBattlefield,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEGIN: &str = Card::BeginTheInvasion;
    const DOMINARIA: &str = Card::InvasionOfDominaria;
    const LANDS: &[&str] = &[
        Card::Plains,
        Card::Island,
        Card::Swamp,
        Card::Mountain,
        Card::Forest,
        Card::Plains,
        Card::Plains,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two battles of the same name yield only one")
            .interaction(&[DOMINARIA])
            .hand(P0, &[BEGIN])
            .battlefield(P0, LANDS)
            .library(P0, &[DOMINARIA, DOMINARIA, Card::Island])
            .actions(&[
                ME.casts(BEGIN),
                ME.x(2),
                Resolve,
                ME.picks_up_to(DOMINARIA),
                ME.controls(DOMINARIA, 1),
                ME.has(Zone::Library, DOMINARIA, 1),
                Resolve,
                ME.life(24),
            ]),
        Scenario::new("an empty library finds nothing")
            .hand(P0, &[BEGIN])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(BEGIN),
                ME.x(2),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, BEGIN, 1),
            ]),
    ];
}
