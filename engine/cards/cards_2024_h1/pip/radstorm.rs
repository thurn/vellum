// Generated from the card store by `just card header`: notes go below the end marker.
//! Radstorm {3}{U}
//! Instant
//!
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
//! Proliferate. (Choose any number of permanents and/or players, then give each another counter of
//! each kind already there.)
// End of the generated card header.
// Provisional (unread 89246d7463e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Radstorm
    .abilities(&[
        Ability::storm(),
        Ability::spell().effect(&Effect::Proliferate),
    ])
    .card();
