// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrench Mind {B}{B}
//! Sorcery
//!
//! Target player discards two cards unless they discard an artifact card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WrenchMind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&unless(
            &discard(target_player(), 2),
            target_player(),
            Cost::of_parts(&[CostPart::discard(Filter::Types(Types::ARTIFACT))]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
