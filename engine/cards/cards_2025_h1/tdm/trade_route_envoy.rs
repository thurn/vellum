// Generated from the card store by `just card header`: notes go below the end marker.
//! Trade Route Envoy {3}{G}
//! Creature — Dog Soldier, 4/3
//!
//! When this creature enters, draw a card if you control a creature with a counter on it. If you
//! don't draw a card this way, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TradeRouteEnvoy
    .abilities(&[when_enters(&sequence(&[
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    with_any_counter(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &draw(you(), 1),
        ),
        if_then(
            Condition::Not(&Condition::Did),
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .card();
