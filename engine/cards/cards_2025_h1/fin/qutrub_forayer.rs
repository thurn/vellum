// Generated from the card store by `just card header`: notes go below the end marker.
//! Qutrub Forayer {2}{B}
//! Creature — Zombie Horror, 3/2
//!
//! When this creature enters, choose one —
//! • Destroy target creature that was dealt damage this turn.
//! • Exile up to two target cards from a single graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QutrubForayer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::DealtDamageThisTurn,
                ]))],
            ),
            Mode::new(
                &exile(target()),
                &[TargetSpec::up_to(2, TargetKind::GraveyardCard, Filter::Any).same_owner()],
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
