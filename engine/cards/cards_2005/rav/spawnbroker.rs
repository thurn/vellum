// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawnbroker {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! When this creature enters, you may exchange control of target creature you control and target
//! creature with power less than or equal to that creature's power an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spawnbroker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ]))
            .with_power_at_most_target(0),
        ])
        .effect(&may(you(), &exchange_control(target(), nth_target(1))))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
