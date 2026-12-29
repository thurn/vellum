// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporary Truce {1}{W}
//! Sorcery
//!
//! Each player may draw up to two cards. For each card less than two a player draws this way, that
//! player gains 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporaryTruce
    .abilities(&[Ability::spell().effect(&draw_then_gain(each_player(), 2, 0, 2))])
    .card();
