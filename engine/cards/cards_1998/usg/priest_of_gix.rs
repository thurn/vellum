// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Gix {2}{B}
//! Creature — Phyrexian Human Cleric Minion, 2/1
//!
//! When this creature enters, add {B}{B}{B}.
// End of the generated card header.
// Provisional (unread b034ba9913b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfGix
    .abilities(&[when_enters(&add_mana_of_kind(
        you(),
        ManaColor::Black,
        Amount::Fixed(3),
    ))])
    .card();
