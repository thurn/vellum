// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyretic Ritual {1}{R}
//! Instant
//!
//! Add {R}{R}{R}.
// End of the generated card header.
// Provisional (unread dc1ab15f0d05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreticRitual
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Fixed(3),
    ))])
    .card();
