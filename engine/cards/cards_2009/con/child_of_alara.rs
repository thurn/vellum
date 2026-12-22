// Generated from the card store by `just card header`: notes go below the end marker.
//! Child of Alara {W}{U}{B}{R}{G}
//! Legendary Creature — Avatar, 6/6
//!
//! Trample
//! When Child of Alara dies, destroy all nonland permanents. They can't be regenerated.
// End of the generated card header.
// Phase draft 987580170612: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChildOfAlara
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&destroy_without_regeneration(permanents(
            Filter::Not(&Filter::Types(Types::LAND)),
        ))),
    ])
    .card();
