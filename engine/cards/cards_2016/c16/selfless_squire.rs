// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfless Squire {3}{W}
//! Creature — Human Soldier, 1/1
//!
//! Flash
//! When this creature enters, prevent all damage that would be dealt to you this turn.
//! Whenever damage that would be dealt to you is prevented, put that many +1/+1 counters on this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelflessSquire
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&prevent_damage(
            Recipients::Players(you()),
            Prevention::All,
            None,
            PreventSide::To,
            false,
        )),
        Ability::triggered(&Trigger::damage_prevented_to(Players::You)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
    ])
    .card();
