// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Hands {1}{R}
//! Instant
//!
//! Burning Hands deals 2 damage to target creature or planeswalker. If that permanent is green,
//! Burning Hands deals 6 damage instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningHands
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::If {
                condition: &Condition::Is(target(), Filter::Colors(Colors::GREEN)),
                then: &Amount::Fixed(6),
                otherwise: &Amount::Fixed(2),
            },
        })])
    .card();
