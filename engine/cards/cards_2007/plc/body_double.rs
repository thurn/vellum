// Generated from the card store by `just card header`: notes go below the end marker.
//! Body Double {4}{U}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of any creature card in a graveyard.
// End of the generated card header.
// Provisional (unread ff13768b9504, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BodyDouble
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy_of_card(
        &Filter::Types(Types::CREATURE),
        None,
        None,
    ))])
    .card();
