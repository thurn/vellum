// Generated from the card store by `just card header`: notes go below the end marker.
//! Saprazzan Raider {2}{U}
//! Creature — Merfolk, 1/2
//!
//! When this creature becomes blocked, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 06e53dbb00f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaprazzanRaider
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&return_to_hand(this()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
