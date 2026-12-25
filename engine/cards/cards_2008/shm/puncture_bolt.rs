// Generated from the card store by `just card header`: notes go below the end marker.
//! Puncture Bolt {1}{R}
//! Instant
//!
//! Puncture Bolt deals 1 damage to target creature. Put a -1/-1 counter on that creature.
// End of the generated card header.
// Provisional (unread 7feeb62deb0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PunctureBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            add_counters(target(), CounterKind::MinusOne, 1),
        ]))])
    .card();
