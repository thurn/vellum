// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasive Maneuvers {1}{R}
//! Instant
//!
//! Invasive Maneuvers deals 3 damage to target creature. It deals 5 damage instead if you control a
//! Spacecraft.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvasiveManeuvers
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::If {
                condition: &Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Spacecraft),
                        yours(),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                then: &Amount::Fixed(5),
                otherwise: &Amount::Fixed(3),
            },
        })])
    .card();
