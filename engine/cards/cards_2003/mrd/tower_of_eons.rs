// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower of Eons {4}
//! Artifact
//!
//! {8}, {T}: You gain 10 life.
// End of the generated card header.
// Phase draft f8c2462cb998: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerOfEons
    .abilities(&[
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP])).effect(&gain_life(you(), 10))
    ])
    .card();
