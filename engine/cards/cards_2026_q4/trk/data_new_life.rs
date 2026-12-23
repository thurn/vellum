// Generated from the card store by `just card header`: notes go below the end marker.
//! Data, New Life {1}{U}
//! Legendary Artifact Creature — Android Scientist, 0/1
//!
//! Whenever you draw a card, put a +1/+1 counter on Data.
// End of the generated card header.
// Phase draft dec2fb04676f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DataNewLife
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
