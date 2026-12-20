// Generated from the card store by `just card header`: notes go below the end marker.
//! Braidwood Cup {3}
//! Artifact
//!
//! {T}: You gain 1 life.
// End of the generated card header.
// Phase draft bc7d5aa8ea12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraidwoodCup
    .abilities(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])
    .card();
