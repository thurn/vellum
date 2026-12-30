// Generated from the card store by `just card header`: notes go below the end marker.
//! Vegetation Abomination {2}{G}
//! Artifact Creature — Plant Mutant Food, 2/2
//!
//! Deathtouch
//! {T}, Sacrifice this creature: Roll a six-sided die. You gain life equal to the result.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VegetationAbomination
    .keywords(Keywords::DEATHTOUCH)
    .abilities(
        &[Ability::activated(tap_and_sacrifice()).effect(&sequence(&[
            Effect::roll_d(6, &[]),
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vegetation Abomination sacrifices as a cost and gains the result")
                .rolls(&[5])
                .battlefield(P0, &[Card::VegetationAbomination])
                .actions(&[
                    ME.activates(Card::VegetationAbomination, 0),
                    ME.has(Zone::Graveyard, Card::VegetationAbomination, 1),
                    ME.life(20),
                    Resolve,
                    ME.life(25),
                ]),
        ];
}
