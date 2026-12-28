// Generated from the card store by `just card header`: notes go below the end marker.
//! Helicarrier Strike {W}
//! Instant
//!
//! Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 2 or more.)
//! Helicarrier Strike deals 2 damage to target attacking or blocking creature. If this spell was
//! cast using teamwork, it deals 4 damage to that creature instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HelicarrierStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
        ])))
        .effect(&if_else(
            Condition::Paid(CastingKind::Teamwork),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .casting(&[CastingOption::Teamwork(2)])
    .card();
