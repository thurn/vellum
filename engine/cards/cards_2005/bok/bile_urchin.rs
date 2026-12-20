// Generated from the card store by `just card header`: notes go below the end marker.
//! Bile Urchin {B}
//! Creature — Spirit, 1/1
//!
//! Sacrifice this creature: Target player loses 1 life.
// End of the generated card header.
// Phase draft a9462aef7fcc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BileUrchin
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 1))])
    .card();
