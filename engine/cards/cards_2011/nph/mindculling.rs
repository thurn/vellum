// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindculling {5}{U}
//! Sorcery
//!
//! You draw two cards and target opponent discards two cards.
// End of the generated card header.
// Provisional (unread 2a5647151181, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindculling
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[draw(you(), 2), discard(target_player(), 2)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
