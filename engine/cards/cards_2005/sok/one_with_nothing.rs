// Generated from the card store by `just card header`: notes go below the end marker.
//! One with Nothing {B}
//! Instant
//!
//! Discard your hand.
// End of the generated card header.
// Provisional (unread 732e7d1806a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneWithNothing
    .abilities(&[Ability::spell().effect(&Effect::Discard {
        player: you(),
        count: Amount::Count(&hand_of(&Players::You)),
    })])
    .card();
