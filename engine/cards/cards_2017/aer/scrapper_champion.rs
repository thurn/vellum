// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapper Champion {3}{R}
//! Creature — Human Artificer, 2/2
//!
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 062c1144e5d7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapperChampion
    .keywords(Keywords::DOUBLE_STRIKE)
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
