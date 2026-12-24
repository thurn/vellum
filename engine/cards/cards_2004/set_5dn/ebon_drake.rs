// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebon Drake {2}{B}
//! Creature — Drake, 3/3
//!
//! Flying
//! Whenever a player casts a spell, you lose 1 life.
// End of the generated card header.
// Provisional (unread 39d309ef94a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .effect(&lose_life(you(), 1)),
    ])
    .card();
