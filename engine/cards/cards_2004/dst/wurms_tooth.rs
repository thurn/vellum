// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurm's Tooth {2}
//! Artifact
//!
//! Whenever a player casts a green spell, you may gain 1 life.
// End of the generated card header.
// Phase draft 213e73fc87b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WurmsTooth
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::GREEN),
    ))
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
