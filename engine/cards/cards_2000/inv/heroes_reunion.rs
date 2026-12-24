// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroes' Reunion {G}{W}
//! Instant
//!
//! Target player gains 7 life.
// End of the generated card header.
// Provisional (unread 270586891f0a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeroesReunion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&gain_life(target_player(), 7))])
    .card();
