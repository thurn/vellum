// Generated from the card store by `just card header`: notes go below the end marker.
//! Homunculus Horde {3}{U}
//! Creature — Homunculus, 2/2
//!
//! Whenever you draw your second card each turn, create a token that's a copy of this creature.
// End of the generated card header.
// Phase draft 0bf50560e720: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HomunculusHorde
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .effect(&create_copy(you(), this())),
    ])
    .card();
