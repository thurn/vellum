// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Phantom {4}{U}
//! Creature — Illusion, 5/5
//!
//! When this creature deals combat damage, return it to its owner's hand. (Return it only if it
//! survived combat.)
// End of the generated card header.
// Provisional (unread fa5ceee6f75a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeylinePhantom
    .abilities(&[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE).effect(&return_to_hand(this()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
