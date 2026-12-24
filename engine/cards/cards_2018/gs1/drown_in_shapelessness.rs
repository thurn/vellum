// Generated from the card store by `just card header`: notes go below the end marker.
//! Drown in Shapelessness {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 5a39bb9b9b91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownInShapelessness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .card();
