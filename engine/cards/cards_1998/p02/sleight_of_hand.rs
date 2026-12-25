// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleight of Hand {U}
//! Sorcery
//!
//! Look at the top two cards of your library. Put one of them into your hand and the other on the
//! bottom of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SleightOfHand
    .abilities(&[Ability::spell().effect(&dig(you(), 2, taken_into_hand(1), LibraryOrder::Any))])
    .card();
