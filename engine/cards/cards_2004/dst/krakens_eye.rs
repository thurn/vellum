// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraken's Eye {2}
//! Artifact
//!
//! Whenever a player casts a blue spell, you may gain 1 life.
// End of the generated card header.
// Provisional (unread 9d067c3cdde7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrakensEye
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Colors(Colors::BLUE)))
            .effect(&may(you(), &gain_life(you(), 1))),
    ])
    .card();
