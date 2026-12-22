// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorescale Coatl {1}{G}{U}
//! Creature — Snake, 2/2
//!
//! Whenever you draw a card, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 51451206633d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LorescaleCoatl
    .abilities(
        &[
            Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
