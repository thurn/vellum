// Generated from the card store by `just card header`: notes go below the end marker.
//! Shorecrasher Mimic {1}{G/U}
//! Creature — Shapeshifter, 2/1
//!
//! Whenever you cast a spell that's both green and blue, this creature has base power and toughness
//! 5/3 until end of turn and gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOTH: Filter = Filter::All(&[Filter::Colors(Colors::GREEN), Filter::Colors(Colors::BLUE)]);

pub static CARD: CardDef = Printed::ShorecrasherMimic
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, BOTH)).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(3)),
                Modification::AddKeywords(Keywords::TRAMPLE),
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
