// Generated from the card store by `just card header`: notes go below the end marker.
//! Hinder {1}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell is countered this way, put that card on your choice of the
//! top or bottom of its owner's library instead of into that player's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hinder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter_to_your_choice_of_library_end(target()))])
    .card();
