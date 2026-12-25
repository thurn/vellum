// Generated from the card store by `just card header`: notes go below the end marker.
//! Voracious Hatchling {3}{W/B}
//! Creature — Elemental, 6/6
//!
//! Lifelink
//! This creature enters with four -1/-1 counters on it.
//! Whenever you cast a white spell, remove a -1/-1 counter from this creature.
//! Whenever you cast a black spell, remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (unread 5ac8ace78991, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoraciousHatchling
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .card();
