// Generated from the card store by `just card header`: notes go below the end marker.
//! Neelix, Moral Support {1}{G}
//! Legendary Creature — Talaxian Advisor, 1/1
//!
//! When Neelix enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token:
//! You gain 3 life.")
//! Whenever you gain life, put a +1/+1 counter on Neelix.
// End of the generated card header.
// Provisional (unread da4576319406, rulings, ui): `just set debt` says what is left to settle.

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
