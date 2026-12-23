// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirsdag Cultist {2}{R}{R}
//! Creature — Human Shaman, 2/2
//!
//! {R}, {T}, Sacrifice a creature: This creature deals 2 damage to any target.
// End of the generated card header.
// Phase draft 9141ad26d2dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirsdagCultist
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
