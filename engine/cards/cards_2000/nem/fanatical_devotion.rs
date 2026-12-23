// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatical Devotion {2}{W}
//! Enchantment
//!
//! Sacrifice a creature: Regenerate target creature.
// End of the generated card header.
// Phase draft e6f1a45238b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FanaticalDevotion
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .target(&TargetSpec::creature())
        .effect(&regenerate(target())),
    ])
    .card();
