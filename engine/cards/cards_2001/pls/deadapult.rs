// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadapult {2}{R}
//! Enchantment
//!
//! {R}, Sacrifice a Zombie: This enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 2577fdecfc38, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deadapult
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Zombie))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
