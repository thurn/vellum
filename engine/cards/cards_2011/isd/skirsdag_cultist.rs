// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirsdag Cultist {2}{R}{R}
//! Creature — Human Shaman, 2/2
//!
//! {R}, {T}, Sacrifice a creature: This creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 9141ad26d2dc, rulings, ui): `just set debt` says what is left to settle.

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
