// Generated from the card store by `just card header`: notes go below the end marker.
//! Deny Reality {3}{U}{B}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Phase draft 4c9c8cb6fba8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenyReality
    .abilities(&[
        Ability::cascade(),
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();
