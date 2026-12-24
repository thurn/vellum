// Generated from the card store by `just card header`: notes go below the end marker.
//! Homunculus Horde {3}{U}
//! Creature — Homunculus, 2/2
//!
//! Whenever you draw your second card each turn, create a token that's a copy of this creature.
// End of the generated card header.
// Provisional (unread 0bf50560e720, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HomunculusHorde
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .effect(&create_copy(you(), this())),
    ])
    .card();
