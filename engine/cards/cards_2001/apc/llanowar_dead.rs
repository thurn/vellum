// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Dead {B}{G}
//! Creature — Zombie Elf, 2/2
//!
//! {T}: Add {B}.
// End of the generated card header.
// Phase draft df75c10feecd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarDead
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
