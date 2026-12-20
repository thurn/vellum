// Generated from the card store by `just card header`: notes go below the end marker.
//! Retribution of the Meek {2}{W}
//! Sorcery
//!
//! Destroy all creatures with power 4 or greater. They can't be regenerated.
// End of the generated card header.
// Phase draft 3b94ee3c59ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RetributionOfTheMeek
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_least(4),
        ])))),
    ])
    .card();
