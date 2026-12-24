// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrenton Cragtreads {2}{W/U}{W/U}
//! Creature — Kithkin Scout, 3/3
//!
//! This creature can't be blocked by red creatures.
// End of the generated card header.
// Provisional (unread 3d7eeb96b865, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrentonCragtreads
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::RED)),
    ))])
    .card();
