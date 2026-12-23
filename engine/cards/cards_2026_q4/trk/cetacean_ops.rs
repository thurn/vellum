// Generated from the card store by `just card header`: notes go below the end marker.
//! Cetacean Ops {3}{U}
//! Creature — Whale Officer, 3/3
//!
//! Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {1}.)
//! Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 0597ac1b9975: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CetaceanOps
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
