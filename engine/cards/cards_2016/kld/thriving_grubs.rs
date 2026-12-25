// Generated from the card store by `just card header`: notes go below the end marker.
//! Thriving Grubs {1}{R}
//! Creature — Gremlin, 2/1
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread ef246896d62f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrivingGrubs
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 2)],
                ),
            ),
            if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 1)),
        ])),
    ])
    .card();
