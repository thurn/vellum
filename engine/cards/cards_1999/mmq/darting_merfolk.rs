// Generated from the card store by `just card header`: notes go below the end marker.
//! Darting Merfolk {1}{U}
//! Creature — Merfolk, 1/1
//!
//! {U}: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft d527b715d039: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DartingMerfolk
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&return_to_hand(this()))])
    .card();
