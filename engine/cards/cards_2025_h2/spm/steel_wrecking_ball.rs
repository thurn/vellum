// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Wrecking Ball {5}
//! Artifact
//!
//! When this artifact enters, it deals 5 damage to target creature.
//! {1}{R}, Discard this card: Destroy target artifact.
// End of the generated card header.
// Provisional (oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelWreckingBall
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
