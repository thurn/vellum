// Generated from the card store by `just card header`: notes go below the end marker.
//! Knights of Dol Amroth {3}{U}
//! Creature — Human Knight, 3/3
//!
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 0a48edf8721d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::KnightsOfDolAmroth
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
