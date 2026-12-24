// Generated from the card store by `just card header`: notes go below the end marker.
//! Caregiver {W}
//! Creature — Human Cleric, 1/1
//!
//! {W}, Sacrifice a creature: Prevent the next 1 damage that would be dealt to any target this
//! turn.
// End of the generated card header.
// Provisional (unread d115728aa309, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Caregiver
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
