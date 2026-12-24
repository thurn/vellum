// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Looter {1}{U}
//! Creature — Merfolk Rogue, 1/1
//!
//! {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 15a0d57db5b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkLooter
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
    ])
    .card();
