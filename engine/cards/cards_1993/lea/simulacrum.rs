// Generated from the card store by `just card header`: notes go below the end marker.
//! Simulacrum {1}{B}
//! Instant
//!
//! You gain life equal to the damage dealt to you this turn. Simulacrum deals damage to target
//! creature you control equal to the damage dealt to you this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The damage dealt to you this turn".
const DAMAGE: Amount = Amount::Tally(Players::You, Tally::DamageTaken, Span::ThisTurn);

pub static CARD: CardDef = Printed::Simulacrum
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: DAMAGE,
            },
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: DAMAGE,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
