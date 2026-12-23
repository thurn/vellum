// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullmead Cauldron {4}
//! Artifact
//!
//! {T}: You gain 1 life.
//! {T}, Discard a card: You gain 3 life.
// End of the generated card header.
// Phase draft d443de2adaad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullmeadCauldron
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
        ]))
        .effect(&gain_life(you(), 3)),
    ])
    .card();
