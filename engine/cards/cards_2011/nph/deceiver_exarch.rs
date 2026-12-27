// Generated from the card store by `just card header`: notes go below the end marker.
//! Deceiver Exarch {2}{U}
//! Creature — Phyrexian Cleric, 1/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, choose one —
//! • Untap target permanent you control.
//! • Tap target permanent an opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeceiverExarch
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &Effect::Untap(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Whose(&Players::You),
                )],
            ),
            Mode::new(
                &Effect::Tap(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Whose(&Players::EachOpponent),
                )],
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
