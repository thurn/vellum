// Generated from the card store by `just card header`: notes go below the end marker.
//! Bringer of the Last Gift {6}{B}{B}
//! Creature — Vampire Demon, 6/6
//!
//! Flying
//! When this creature enters, if you cast it, each player sacrifices all other creatures they
//! control. Then each player returns all creature cards from their graveyard that weren't put there
//! this way to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BringerOfTheLastGift
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        sacrifice(Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: creature(),
        })),
        Effect::OwnersPut(&return_to_battlefield(except_those(&Objects::All {
            zone: Zone::Graveyard,
            filter: creature(),
        }))),
    ]))
    .only_if(&Condition::Cast(Objects::This))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
