// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurm's Tooth {2}
//! Artifact
//!
//! Whenever a player casts a green spell, you may gain 1 life.
// End of the generated card header.
// Provisional (unread 213e73fc87b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WurmsTooth
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::GREEN),
    ))
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
