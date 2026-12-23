// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeletal Kathari {4}{B}
//! Creature — Bird Skeleton, 3/2
//!
//! Flying
//! {B}, Sacrifice a creature: Regenerate this creature.
// End of the generated card header.
// Phase draft 1d84d9f05f00: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletalKathari
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&regenerate(this()))])
    .card();
