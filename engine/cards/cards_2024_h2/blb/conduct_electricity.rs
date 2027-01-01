// Generated from the card store by `just card header`: notes go below the end marker.
//! Conduct Electricity {4}{R}
//! Instant
//!
//! Conduct Electricity deals 6 damage to target creature and 2 damage to up to one target creature
//! token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DAMAGE: [(Recipients, Amount); 2] = [
    (Recipients::Permanents(target()), Amount::Fixed(6)),
    (Recipients::Permanents(nth_target(1)), Amount::Fixed(2)),
];

pub static CARD: CardDef = Printed::ConductElectricity
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Token]),
            ),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &DAMAGE,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
