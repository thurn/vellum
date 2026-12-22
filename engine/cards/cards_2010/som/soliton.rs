// Generated from the card store by `just card header`: notes go below the end marker.
//! Soliton {5}
//! Artifact Creature — Construct, 3/4
//!
//! {U}: Untap this creature.
// End of the generated card header.
// Phase draft ecc66ce60668: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soliton
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(this()))])
    .card();
