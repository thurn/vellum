// Generated from the card store by `just card header`: notes go below the end marker.
//! Falcon, Joaquin Torres {2}{W}
//! Legendary Creature — Bird Human Hero, 2/2
//!
//! Flying, lifelink
//! Battalion — Whenever Falcon and at least two other creatures attack, put a +1/+1 counter on him
//! and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 8cd6d24179fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalconJoaquinTorres
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            scry(you(), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
