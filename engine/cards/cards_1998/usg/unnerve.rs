// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnerve {3}{B}
//! Sorcery
//!
//! Each opponent discards two cards.
// End of the generated card header.
// Provisional (unread 067d4f38afa1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unnerve
    .abilities(&[Ability::spell().effect(&discard(each_opponent(), 2))])
    .card();
