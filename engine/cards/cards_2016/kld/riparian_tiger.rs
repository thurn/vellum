// Generated from the card store by `just card header`: notes go below the end marker.
//! Riparian Tiger {3}{G}{G}
//! Creature — Cat, 4/4
//!
//! Trample
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}{E}. If you do, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 48a61d1258e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiparianTiger
    .keywords(Keywords::TRAMPLE)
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
            if_then(
                if_you_do(),
                &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            ),
        ])),
    ])
    .card();
