// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Mirror {4}{B}{B}
//! Creature — Human Wizard, 4/2
//!
//! {T}, Sacrifice this creature: Exchange life totals with target opponent. Activate only during
//! your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheMirror
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .target(&TargetSpec::opponent())
            .effect(&exchange_life(target_player())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
