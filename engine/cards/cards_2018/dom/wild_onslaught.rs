// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Onslaught {3}{G}
//! Instant
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Put a +1/+1 counter on each creature you control. If this spell was kicked, put two +1/+1
//! counters on each creature you control instead.
// End of the generated card header.
// Provisional (unread 50d34e61518e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildOnslaught
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            2,
        ),
        &add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
