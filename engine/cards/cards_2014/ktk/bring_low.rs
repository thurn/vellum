// Generated from the card store by `just card header`: notes go below the end marker.
//! Bring Low {3}{R}
//! Instant
//!
//! Bring Low deals 3 damage to target creature. If that creature has a +1/+1 counter on it, Bring
//! Low deals 5 damage to it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BringLow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), with_counter(CounterKind::PlusOne)),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        ))])
    .card();
