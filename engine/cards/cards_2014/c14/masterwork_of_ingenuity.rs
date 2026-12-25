// Generated from the card store by `just card header`: notes go below the end marker.
//! Masterwork of Ingenuity {1}
//! Artifact — Equipment
//!
//! You may have this Equipment enter as a copy of any Equipment on the battlefield.
// End of the generated card header.
// Provisional (unread 2189fb0fa85c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterworkOfIngenuity
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Subtype(Subtype::Equipment),
        None,
    ))])
    .card();
