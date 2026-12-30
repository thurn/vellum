// Generated from the card store by `just card header`: notes go below the end marker.
//! Atomwheel Acrobats {3}{G}
//! Creature — Elf Performer, 3/2
//!
//! Whenever you roll a 1 or 2, put that many +1/+1 counters on this creature.
//! {2}{G}: Roll a six-sided die.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtomwheelAcrobats
    .abilities(&[
        Ability::triggered(&Trigger::rolled_in_range(Players::You, 1, 2)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::DieResult,
            },
        ),
        Ability::activated(Cost::of(mana("{2}{G}"), &[])).effect(&Effect::roll_dice(
            &Amount::Fixed(1),
            6,
            &[],
        )),
    ])
    .card();
