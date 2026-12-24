// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Mantra {1}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, you may gain 1 life.
// End of the generated card header.
// Provisional (unread ca04f4aa060d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjanisMantra
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &gain_life(you(), 1))),
    ])
    .card();
