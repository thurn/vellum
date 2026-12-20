// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorilla Chieftain {2}{G}{G}
//! Creature — Ape, 3/3
//!
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 9c713416a1b8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorillaChieftain
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
