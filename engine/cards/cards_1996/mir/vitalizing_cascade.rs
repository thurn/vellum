// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitalizing Cascade {X}{G}{W}
//! Instant
//!
//! You gain X plus 3 life.
// End of the generated card header.
// Provisional (unread a0dfdf6a54c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VitalizingCascade
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Plus(3, &Amount::X),
    })])
    .card();
