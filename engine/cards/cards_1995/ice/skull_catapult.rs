// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Catapult {4}
//! Artifact
//!
//! {1}, {T}, Sacrifice a creature: This artifact deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 987803f995f3, rulings, ui): `just set debt` says what is left to settle.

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
