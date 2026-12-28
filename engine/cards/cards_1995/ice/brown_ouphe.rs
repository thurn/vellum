// Generated from the card store by `just card header`: notes go below the end marker.
//! Brown Ouphe {G}
//! Creature — Ouphe, 1/1
//!
//! {1}{G}, {T}: Counter target activated ability from an artifact source. (Mana abilities can't be
//! targeted.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrownOuphe
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::ActivatedAbility,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&counter(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
