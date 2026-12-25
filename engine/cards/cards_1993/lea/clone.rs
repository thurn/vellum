// Generated from the card store by `just card header`: notes go below the end marker.
//! Clone {3}{U}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield.
// End of the generated card header.
// Provisional (unread 11d4f62ddf05, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Clone
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        None,
    ))])
    .card();
