// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmaw {3}{R}{R}
//! Creature — Elemental, 4/4
//!
//! {1}, Sacrifice a nonland permanent: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread d59f09041e5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Magmaw
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Not(&Filter::Types(
            Types::LAND,
        )))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
