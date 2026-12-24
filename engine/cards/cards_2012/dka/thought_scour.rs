// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Scour {U}
//! Instant
//!
//! Target player mills two cards.
//! Draw a card.
// End of the generated card header.
// Provisional (unread b28ddbe42af3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtScour
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[mill(target_player(), 2), draw(you(), 1)]))])
    .card();
