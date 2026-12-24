// Generated from the card store by `just card header`: notes go below the end marker.
//! Cetacean Ops {3}{U}
//! Creature — Whale Officer, 3/3
//!
//! Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {1}.)
//! Whenever you cast a noncreature spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 0597ac1b9975, rulings, ui): `just set debt` says what is left to settle.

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
