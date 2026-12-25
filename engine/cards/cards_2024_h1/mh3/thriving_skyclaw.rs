// Generated from the card store by `just card header`: notes go below the end marker.
//! Thriving Skyclaw {2}{R}{R}
//! Creature — Cat Dragon, 3/2
//!
//! Flying
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! Whenever this creature attacks, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrivingSkyclaw
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 3)],
                ),
            ),
            if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 1)),
        ])),
    ])
    .card();
