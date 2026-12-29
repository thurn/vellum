// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverquill Charm {W}{B}
//! Instant
//!
//! Choose one —
//! • Put two +1/+1 counters on target creature.
//! • Exile target creature with power 2 or less.
//! • Each opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverquillCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 2),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                power_at_most(2),
            ]))],
        ),
        Mode::new(
            &sequence(&[lose_life(each_opponent(), 3), gain_life(you(), 3)]),
            &[],
        ),
    ]))])
    .card();
