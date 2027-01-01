// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpentine Spike {5}{R}{R}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Serpentine Spike deals 2 damage to target creature, 3 damage to another target creature, and 4
//! damage to a third target creature. If a creature dealt damage this way would die this turn,
//! exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentineSpike
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature().distinct(),
            TargetSpec::creature().distinct(),
        ])
        .effect(&sequence(&[
            Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::Permanents(nth_target(0)), Amount::Fixed(2)),
                    (Recipients::Permanents(nth_target(1)), Amount::Fixed(3)),
                    (Recipients::Permanents(nth_target(2)), Amount::Fixed(4)),
                ],
            }),
            // "Those" are only what was dealt damage.
            exile_instead_if_dies_this_turn(Objects::Matching(&Objects::Those, creature())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
