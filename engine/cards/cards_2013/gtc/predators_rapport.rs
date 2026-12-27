// Generated from the card store by `just card header`: notes go below the end marker.
//! Predator's Rapport {2}{G}
//! Instant
//!
//! Choose target creature you control. You gain life equal to that creature's power plus its
//! toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatorsRapport
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Sum(&Amount::Power(target()), &Amount::Toughness(target())),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
