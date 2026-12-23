// Generated from the card store by `just card header`: notes go below the end marker.
//! Neelix, Moral Support {1}{G}
//! Legendary Creature — Talaxian Advisor, 1/1
//!
//! When Neelix enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token:
//! You gain 3 life.")
//! Whenever you gain life, put a +1/+1 counter on Neelix.
// End of the generated card header.
// Phase draft da4576319406: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::NeelixMoralSupport
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card()
    .creating(&[&FOOD]);
