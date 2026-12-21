// Generated from the card store by `just card header`: notes go below the end marker.
//! Votary of the Conclave {W}
//! Creature — Human Soldier, 1/1
//!
//! {2}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 89fff241a373: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VotaryOfTheConclave
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&regenerate(this()))])
    .card();
