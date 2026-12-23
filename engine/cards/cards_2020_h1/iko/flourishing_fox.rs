// Generated from the card store by `just card header`: notes go below the end marker.
//! Flourishing Fox {W}
//! Creature — Fox, 1/1
//!
//! Whenever you cycle another card, put a +1/+1 counter on this creature.
//! Cycling {1} ({1}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft ea7dcab31883: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlourishingFox
    .abilities(&[
        Ability::triggered(
            &const { Trigger::cycles(Players::You, vellum_card::Subject::Another(Filter::Any)) },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::cycling(mana("{1}")),
    ])
    .card();
