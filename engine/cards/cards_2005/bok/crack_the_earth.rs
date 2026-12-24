// Generated from the card store by `just card header`: notes go below the end marker.
//! Crack the Earth {R}
//! Sorcery — Arcane
//!
//! Each player sacrifices a permanent of their choice.
// End of the generated card header.
// Provisional (unread 5d0802946a20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrackTheEarth
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(each_player(), Filter::Any, 1))])
    .card();
