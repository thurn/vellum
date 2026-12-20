// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Price {3}{B}
//! Sorcery
//!
//! Look at the top four cards of your library. Put two of them into your hand and the rest on the
//! bottom of your library in any order. You lose 2 life.
// End of the generated card header.
// Phase draft 1c20a98214a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodPrice
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig(you(), 4, taken_into_hand(2), LibraryOrder::Any),
        lose_life(you(), 2),
    ]))])
    .card();
