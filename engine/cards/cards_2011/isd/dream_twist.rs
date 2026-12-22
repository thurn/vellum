// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Twist {U}
//! Instant
//!
//! Target player mills three cards.
//! Flashback {1}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 7e55c7c35f89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamTwist
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 3))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U}"),
        parts: &[],
    }])
    .card();
