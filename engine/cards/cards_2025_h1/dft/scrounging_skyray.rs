// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrounging Skyray {1}{U}
//! Creature — Fish Pirate, 1/2
//!
//! Flying
//! Whenever you discard one or more cards, put that many +1/+1 counters on this creature.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 8769984d9f15: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScroungingSkyray
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You).batched()).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            },
        ),
        Ability::cycling(mana("{2}")),
    ])
    .card();
