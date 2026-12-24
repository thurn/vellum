// Generated from the card store by `just card header`: notes go below the end marker.
//! Child of Alara {W}{U}{B}{R}{G}
//! Legendary Creature — Avatar, 6/6
//!
//! Trample
//! When Child of Alara dies, destroy all nonland permanents. They can't be regenerated.
// End of the generated card header.
// Provisional (unread 987580170612, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChildOfAlara
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&destroy_without_regeneration(permanents(
            Filter::Not(&Filter::Types(Types::LAND)),
        ))),
    ])
    .card();
