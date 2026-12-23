// Generated from the card store by `just card header`: notes go below the end marker.
//! Toadstool Admirer {G}
//! Creature — Ouphe, 1/1
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! {3}{G}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 03f0d94c24fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToadstoolAdmirer
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
