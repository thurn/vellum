// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr's Cause {2}{W}
//! Enchantment
//!
//! Sacrifice a creature: The next time a source of your choice would deal damage to any target this
//! turn, prevent that damage.
// End of the generated card header.
// Provisional (unread 325c0eb20c63, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MartyrsCause
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .target(&TargetSpec::any_target())
        .effect(&prevent_damage(
            Recipients::target(SpecIx::new(0)),
            Prevention::NextTime,
            Some(&Filter::Any),
            PreventSide::To,
            false,
        )),
    ])
    .card();
