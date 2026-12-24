// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Ghoul {1}{B}
//! Creature — Dauthi Zombie, 1/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever a creature with shadow dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread d47d6ae58594, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::SHADOW),
    ])),
);

pub static CARD: CardDef = Printed::DauthiGhoul
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
