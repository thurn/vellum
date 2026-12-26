// Generated from the card store by `just card header`: notes go below the end marker.
//! Harness Infinity {1}{B}{B}{B}{G}{G}{G}
//! Instant
//!
//! Exchange your hand and graveyard.
//! Exile Harness Infinity.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarnessInfinity
    .abilities(&[
        Ability::spell().effect(&sequence(&[exchange_hand_and_graveyard(), exile(this())]))
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARNESS: &str = Card::HarnessInfinity;
    const BEARS: &str = Card::GrizzlyBears;
    const ELVES: &str = Card::LlanowarElves;
    const MYSTIC: &str = Card::ElvishMystic;
    const BASE: Scenario = Scenario::setup().battlefield(
        P0,
        &[
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
        ],
    );

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Harness Infinity: the hand and graveyard change places")
            .interaction(&[ELVES, MYSTIC])
            .hand(P0, &[HARNESS, BEARS])
            .graveyard(P0, &[ELVES, MYSTIC])
            .actions(&[
                ME.casts(HARNESS),
                Resolve,
                ME.has(Zone::Hand, ELVES, 1),
                ME.has(Zone::Hand, MYSTIC, 1),
                ME.has(Zone::Hand, BEARS, 0),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Graveyard, ELVES, 0),
                ME.has(Zone::Exile, HARNESS, 1),
            ]),
        BASE.titled("Harness Infinity: an empty graveyard still takes the hand")
            .hand(P0, &[HARNESS, BEARS])
            .actions(&[
                ME.casts(HARNESS),
                Resolve,
                ME.has(Zone::Hand, BEARS, 0),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
