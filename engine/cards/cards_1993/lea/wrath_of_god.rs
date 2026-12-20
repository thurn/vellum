// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrath of God {2}{W}{W}
//! Sorcery
//!
//! Destroy all creatures. They can't be regenerated.
// End of the generated card header.
// Phase draft b7c2fb75fa50: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrathOfGod
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::Types(
            Types::CREATURE,
        )))),
    ])
    .card();
