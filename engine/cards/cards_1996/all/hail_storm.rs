// Generated from the card store by `just card header`: notes go below the end marker.
//! Hail Storm {1}{G}{G}
//! Instant
//!
//! Hail Storm deals 2 damage to each attacking creature and 1 damage to you and each creature you
//! control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HailStorm
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (
                    Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ]))),
                    Amount::Fixed(2),
                ),
                (
                    Recipients::Both(
                        Players::You,
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    Amount::Fixed(1),
                ),
            ],
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
