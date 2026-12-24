// Generated from the card store by `just card header`: notes go below the end marker.
//! Darting Merfolk {1}{U}
//! Creature — Merfolk, 1/1
//!
//! {U}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread d527b715d039, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DartingMerfolk
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&return_to_hand(this()))])
    .card();
