// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrostatic Bolt {R}
//! Instant
//!
//! Electrostatic Bolt deals 2 damage to target creature. If it's an artifact creature,
//! Electrostatic Bolt deals 4 damage to it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_CREATURE: Condition = Condition::Is(
    target(),
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
);

pub static CARD: CardDef = Printed::ElectrostaticBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::If {
                condition: &ARTIFACT_CREATURE,
                then: &Amount::Fixed(4),
                otherwise: &Amount::Fixed(2),
            },
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
