// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Nectar {1}{W}
//! Sorcery
//!
//! You gain 4 life.
// End of the generated card header.
// Provisional (unread b2e107bdb1df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredNectar
    .abilities(&[Ability::spell().effect(&gain_life(you(), 4))])
    .card();
