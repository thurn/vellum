// Generated from the card store by `just card header`: notes go below the end marker.
//! Voltaic Brawler {R}{G}
//! Creature — Human Warrior, 3/2
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}. If you do, it gets +1/+1 and gains trample
//! until end of turn.
// End of the generated card header.
// Provisional (unread 36465930f6be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoltaicBrawler
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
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
                &modify(
                    this(),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();
