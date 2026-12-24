// Generated from the card store by `just card header`: notes go below the end marker.
//! Sculpting Steel {3}
//! Artifact
//!
//! You may have this artifact enter as a copy of any artifact on the battlefield.
// End of the generated card header.
// Provisional (unread ab869ef7a616, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SculptingSteel
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::ARTIFACT),
        None,
    ))])
    .card();
