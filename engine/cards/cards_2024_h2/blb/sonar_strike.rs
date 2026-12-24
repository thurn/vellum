// Generated from the card store by `just card header`: notes go below the end marker.
//! Sonar Strike {1}{W}
//! Instant
//!
//! Sonar Strike deals 4 damage to target attacking, blocking, or tapped creature. You gain 3 life
//! if you control a Bat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SonarStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking, Filter::Tapped]),
        ])))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Bat),
                        yours(),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &gain_life(you(), 3),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
