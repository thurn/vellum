// Generated from the card store by `just card header`: notes go below the end marker.
//! Deny Reality {3}{U}{B}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 4c9c8cb6fba8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DenyReality
    .abilities(&[
        Ability::cascade(),
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
    ])
    .card();
