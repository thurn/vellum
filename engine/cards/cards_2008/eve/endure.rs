// Generated from the card store by `just card header`: notes go below the end marker.
//! Endure {3}{W}{W}
//! Instant
//!
//! Prevent all damage that would be dealt to you and permanents you control this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Endure
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Both(Players::You, permanents(yours())),
        Prevention::All,
        None,
        PreventSide::To,
        false,
    ))])
    .card();
