// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyretic Ritual {1}{R}
//! Instant
//!
//! Add {R}{R}{R}.
// End of the generated card header.
// Phase draft dc1ab15f0d05: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreticRitual
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Fixed(3),
    ))])
    .card();
