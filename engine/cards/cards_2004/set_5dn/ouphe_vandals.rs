// Generated from the card store by `just card header`: notes go below the end marker.
//! Ouphe Vandals {2}{G}
//! Creature — Ouphe Rogue, 2/2
//!
//! {G}, Sacrifice this creature: Counter target activated ability from an artifact source and
//! destroy that artifact if it's on the battlefield. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OupheVandals
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::ActivatedAbility,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                counter(target()),
                destroy(Objects::SourcesToCounter),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
