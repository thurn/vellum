// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake of Vultures {3}{B}
//! Creature — Bird, 3/1
//!
//! Flying
//! {1}{B}, Sacrifice a creature: Regenerate this creature.
// End of the generated card header.
// Phase draft 75f19d377243: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeOfVultures
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&regenerate(this()))])
    .card();
