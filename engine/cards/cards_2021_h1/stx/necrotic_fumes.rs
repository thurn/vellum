// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrotic Fumes {1}{B}{B}
//! Sorcery — Lesson
//!
//! As an additional cost to cast this spell, exile a creature you control.
//! Exile target creature or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecroticFumes
    .additional_cost(&[CostPart::exile(
        1,
        Zone::Battlefield,
        creature_you_control(),
    )])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&exile(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
