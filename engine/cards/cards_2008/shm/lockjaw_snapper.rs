// Generated from the card store by `just card header`: notes go below the end marker.
//! Lockjaw Snapper {4}
//! Artifact Creature — Scarecrow, 2/2
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! When this creature dies, put a -1/-1 counter on each creature with a -1/-1 counter on it.
// End of the generated card header.
// Provisional (unread 945029f6ed9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LockjawSnapper
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            with_counter(CounterKind::MinusOne),
        ])),
        CounterKind::MinusOne,
        1,
    ))])
    .card();
