// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasp of Phantoms {3}{U}
//! Sorcery
//!
//! Put target creature on top of its owner's library.
//! Flashback {7}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 64cb3d1f30c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspOfPhantoms
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{U}"),
        parts: &[],
    }])
    .card();
