// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon's Horn {2}
//! Artifact
//!
//! Whenever a player casts a black spell, you may gain 1 life.
// End of the generated card header.
// Phase draft 3c9fc3ec58ce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonsHorn
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::BLACK),
    ))
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
