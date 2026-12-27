// Generated from the card store by `just card header`: notes go below the end marker.
//! Homing Lightning {2}{R}{R}
//! Instant
//!
//! Homing Lightning deals 4 damage to target creature and each other creature with the same name as
//! that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const OTHERS: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    Filter::SameNameAs(&THAT),
])));

pub static CARD: CardDef = Printed::HomingLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::And(&THAT, &OTHERS)),
            amount: Amount::Fixed(4),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
