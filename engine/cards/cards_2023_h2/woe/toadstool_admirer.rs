// Generated from the card store by `just card header`: notes go below the end marker.
//! Toadstool Admirer {G}
//! Creature — Ouphe, 1/1
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! {3}{G}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 03f0d94c24fa, rulings, ui): `just set debt` says what is left to settle.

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
