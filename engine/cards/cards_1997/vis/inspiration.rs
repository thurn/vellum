// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiration {3}{U}
//! Instant
//!
//! Target player draws two cards.
// End of the generated card header.
// Provisional (unread 89c34cf7e60a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Inspiration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 2))])
    .card();
