// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightsky Mimic {1}{W/B}
//! Creature — Shapeshifter, 2/1
//!
//! Whenever you cast a spell that's both white and black, this creature has base power and
//! toughness 4/4 until end of turn and gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Filter = Filter::All(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLACK)]);

pub static CARD: CardDef = Printed::NightskyMimic
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, BOTH)).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
