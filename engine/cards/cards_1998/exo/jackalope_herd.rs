// Generated from the card store by `just card header`: notes go below the end marker.
//! Jackalope Herd {3}{G}
//! Creature — Rabbit Beast, 4/5
//!
//! When you cast a spell, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 93fa3a4af66a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JackalopeHerd
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .effect(&return_to_hand(this())),
    ])
    .card();
