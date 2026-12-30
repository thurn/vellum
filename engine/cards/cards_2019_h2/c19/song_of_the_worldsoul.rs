// Generated from the card store by `just card header`: notes go below the end marker.
//! Song of the Worldsoul {4}{W}{W}
//! Enchantment
//!
//! Whenever you cast a spell, populate. (Create a token that's a copy of a creature token you
//! control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SongOfTheWorldsoul
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&populate()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::SongOfTheWorldsoul;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Song of the Worldsoul copies a creature token when its controller casts a spell",
    )
    .battlefield(
        P0,
        &[
            CARD_NAME,
            Card::Forest,
            Card::Forest,
            Card::Plains,
            Card::Plains,
        ],
    )
    .hand(P0, &[Card::CallOfTheConclave, Card::CallOfTheConclave])
    .interaction(&[Card::CallOfTheConclave])
    .actions(&[
        ME.casts(Card::CallOfTheConclave),
        Resolve,
        Resolve,
        ME.controls("Centaur Token", 1),
        ME.casts(Card::CallOfTheConclave),
        Resolve,
        ME.controls("Centaur Token", 2),
    ])];
}
