// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Catapult {4}
//! Artifact
//!
//! {1}, {T}, Sacrifice a creature: This artifact deals 2 damage to any target.
// End of the generated card header.
// Phase draft 987803f995f3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullCatapult
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
