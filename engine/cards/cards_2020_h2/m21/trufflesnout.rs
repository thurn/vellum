// Generated from the card store by `just card header`: notes go below the end marker.
//! Trufflesnout {2}{G}
//! Creature — Boar, 2/2
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature.
//! • You gain 4 life.
// End of the generated card header.
// Provisional (unread 0d2dabc9262f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Trufflesnout
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
            Mode::new(&gain_life(you(), 4), &[]),
        ])),
    ])
    .card();
