// Generated from the card store by `just card header`: notes go below the end marker.
//! Worthy Cost {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Exile target creature or planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorthyCost
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])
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
