// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of the Hunt {1}{G}{G}
//! Creature — Wolf Spirit, 3/3
//!
//! Flash
//! When this creature enters, each other creature you control that's a Wolf or a Werewolf gets
//! +0/+3 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfTheHunt
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Wolf),
                Filter::Subtype(Subtype::Werewolf),
            ]),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::ModifyPt(0, 3)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
