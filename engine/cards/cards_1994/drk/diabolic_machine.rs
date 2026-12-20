// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Machine {7}
//! Artifact Creature — Construct, 4/4
//!
//! {3}: Regenerate this creature.
// End of the generated card header.
// Phase draft 84e08f89fe8f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiabolicMachine
    .abilities(&[Ability::activated(Cost::mana(mana("{3}"))).effect(&regenerate(this()))])
    .card();
