// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Despair {1}{W}{B}
//! Enchantment
//!
//! {1}, Sacrifice a creature: The next time a source of your choice would deal damage to any target
//! this turn, prevent that damage.
// End of the generated card header.
// Provisional (unread cf3dca853a1c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CircleOfDespair
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&prevent_damage(
        Recipients::target(SpecIx::new(0)),
        Prevention::NextTime,
        Some(&Filter::Any),
        PreventSide::To,
        false,
    ))])
    .card();
