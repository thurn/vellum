// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Image {2}{U}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of a creature you control.
// End of the generated card header.
// Provisional (unread 2affac673997, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorImage
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        None,
    ))])
    .card();
