// Generated from the card store by `just card header`: notes go below the end marker.
//! Ebon Drake {2}{B}
//! Creature — Drake, 3/3
//!
//! Flying
//! Whenever a player casts a spell, you lose 1 life.
// End of the generated card header.
// Phase draft 39d309ef94a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EbonDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .effect(&lose_life(you(), 1)),
    ])
    .card();
