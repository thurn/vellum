// Generated from the card store by `just card header`: notes go below the end marker.
//! Soothing Balm {1}{W}
//! Instant
//!
//! Target player gains 5 life.
// End of the generated card header.
// Provisional (unread 20f685ff1071, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoothingBalm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&gain_life(target_player(), 5))])
    .card();
