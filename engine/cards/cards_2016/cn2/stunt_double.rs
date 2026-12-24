// Generated from the card store by `just card header`: notes go below the end marker.
//! Stunt Double {3}{U}
//! Creature — Shapeshifter, 0/0
//!
//! Flash
//! You may have this creature enter as a copy of any creature on the battlefield.
// End of the generated card header.
// Provisional (unread c73360bae65b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StuntDouble
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        None,
    ))])
    .card();
