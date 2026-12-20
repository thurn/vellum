// Generated from the card store by `just card header`: notes go below the end marker.
//! One with Nothing {B}
//! Instant
//!
//! Discard your hand.
// End of the generated card header.
// Phase draft 732e7d1806a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneWithNothing
    .abilities(&[Ability::spell().effect(&Effect::Discard {
        player: you(),
        count: Amount::Count(&hand_of(&Players::You)),
    })])
    .card();
