// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Claw {2}
//! Artifact
//!
//! Whenever a player casts a red spell, you may gain 1 life.
// End of the generated card header.
// Provisional (unread c57cfef959ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsClaw
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Colors(Colors::RED)))
            .effect(&may(you(), &gain_life(you(), 1))),
    ])
    .card();
