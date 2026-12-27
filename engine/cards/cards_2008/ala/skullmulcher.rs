// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullmulcher {4}{G}
//! Creature — Elemental, 3/3
//!
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
//! When this creature enters, draw a card for each creature it devoured.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skullmulcher
    .abilities(&[
        Ability::devour(1),
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Devoured(Objects::This),
        }),
    ])
    .card();
