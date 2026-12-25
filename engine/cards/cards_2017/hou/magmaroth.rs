// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmaroth {3}{R}
//! Creature — Elemental, 5/5
//!
//! At the beginning of your upkeep, put a -1/-1 counter on this creature.
//! Whenever you cast a noncreature spell, remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (unread 71807338a172, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Magmaroth
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::MinusOne, 1)),
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
        ])
        .card();
