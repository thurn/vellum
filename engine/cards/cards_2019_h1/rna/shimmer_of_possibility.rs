// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmer of Possibility {1}{U}
//! Sorcery
//!
//! Look at the top four cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread 0e06ed8db640, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmerOfPossibility
    .abilities(&[Ability::spell().effect(&dig(you(), 4, taken_into_hand(1), LibraryOrder::Random))])
    .card();
