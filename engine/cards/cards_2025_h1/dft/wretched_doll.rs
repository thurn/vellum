// Generated from the card store by `just card header`: notes go below the end marker.
//! Wretched Doll {1}{B}
//! Artifact Creature — Toy, 3/1
//!
//! {B}, {T}: Surveil 1. (Look at the top card of your library. You may put that card into your
//! graveyard.)
// End of the generated card header.
// Phase draft d3a70400983a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WretchedDoll
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP])).effect(&surveil(you(), 1))
    ])
    .card();
