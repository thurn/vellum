// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Urabrask {2}{R}
//! Creature — Phyrexian Human Cleric, 2/1
//!
//! When this creature enters, add {R}{R}{R}.
// End of the generated card header.
// Provisional (unread 6728c77dde7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfUrabrask
    .abilities(&[when_enters(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Fixed(3),
    ))])
    .card();
