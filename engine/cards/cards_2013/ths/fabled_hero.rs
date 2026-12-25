// Generated from the card store by `just card header`: notes go below the end marker.
//! Fabled Hero {1}{W}{W}
//! Creature — Human Soldier, 2/2
//!
//! Double strike
//! Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread ded265900ac2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FabledHero
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
