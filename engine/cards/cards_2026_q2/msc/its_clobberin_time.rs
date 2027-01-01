// Generated from the card store by `just card header`: notes go below the end marker.
//! It's Clobberin' Time! {2}{G}
//! Sorcery
//!
//! Choose one —
//! • Target creature you control deals damage equal to its power to target creature an opponent
//! controls.
//! • Destroy target artifact or enchantment.
//! Rebound
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ItsClobberinTime
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: target(),
                    to: &Recipients::Permanents(nth_target(1)),
                    amount: Amount::Power(target()),
                }),
                &[
                    TargetSpec::permanent(creature_you_control()),
                    TargetSpec::permanent(Filter::All(&[
                        creature(),
                        Filter::Whose(&Players::EachOpponent),
                    ])),
                ],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                )],
            ),
        ])),
        Ability::rebound(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
