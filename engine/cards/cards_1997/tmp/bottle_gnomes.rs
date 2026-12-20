// Generated from the card store by `just card header`: notes go below the end marker.
//! Bottle Gnomes {3}
//! Artifact Creature — Gnome, 1/3
//!
//! Sacrifice this creature: You gain 3 life.
// End of the generated card header.
// Phase draft 3927b3517009: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BottleGnomes
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&gain_life(you(), 3))
    ])
    .card();
