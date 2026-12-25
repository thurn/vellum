// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherstream Leopard {2}{G}
//! Creature — Cat, 2/3
//!
//! Trample
//! When this creature enters, you get {E} (an energy counter).
//! Whenever this creature attacks, you may pay {E}. If you do, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 990c64bde111, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherstreamLeopard
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 1)),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 1)],
                ),
            ),
            if_then(
                if_you_do(),
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])),
    ])
    .card();
