// Generated from the card store by `just card header`: notes go below the end marker.
//! Marrow Chomper {3}{B}{G}
//! Creature — Zombie Lizard, 3/3
//!
//! Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! twice that many +1/+1 counters on it.)
//! When this creature enters, you gain 2 life for each creature it devoured.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarrowChomper
    .abilities(&[
        Ability::devour(2),
        when_enters(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::Devoured(Objects::This)),
        }),
    ])
    .card();
