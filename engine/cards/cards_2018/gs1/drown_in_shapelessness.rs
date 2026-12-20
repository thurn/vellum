// Generated from the card store by `just card header`: notes go below the end marker.
//! Drown in Shapelessness {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand.
// End of the generated card header.
// Phase draft 5a39bb9b9b91: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownInShapelessness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
