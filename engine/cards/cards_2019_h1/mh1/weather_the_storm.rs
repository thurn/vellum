// Generated from the card store by `just card header`: notes go below the end marker.
//! Weather the Storm {1}{G}
//! Instant
//!
//! You gain 3 life.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (unread 09fae32ef816, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeatherTheStorm
    .abilities(&[
        Ability::spell().effect(&gain_life(you(), 3)),
        Ability::storm(),
    ])
    .card();
