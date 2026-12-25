// Generated from the card store by `just card header`: notes go below the end marker.
//! Jwari Shapeshifter {1}{U}
//! Creature — Shapeshifter Ally, 0/0
//!
//! You may have this creature enter as a copy of any Ally creature on the battlefield.
// End of the generated card header.
// Provisional (unread 0a9ef025863c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JwariShapeshifter
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Ally),
        ]),
        None,
    ))])
    .card();
