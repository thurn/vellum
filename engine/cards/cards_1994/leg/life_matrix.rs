// Generated from the card store by `just card header`: notes go below the end marker.
//! Life Matrix {4}
//! Artifact
//!
//! {4}, {T}: Put a matrix counter on target creature and that creature gains "Remove a matrix
//! counter from this creature: Regenerate this creature." Activate only during your upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifeMatrix
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Matrix, 1),
                modify(target(), &[Modification::grant(0)], Duration::Indefinite),
            ]))
            .during_your_upkeep()],
    )
    .grants(&[
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Matrix)]))
            .effect(&regenerate(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
