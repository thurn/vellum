// Generated from the card store by `just card header`: notes go below the end marker.
//! Experimental Augury {1}{U}
//! Instant
//!
//! Look at the top three cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in any order. Proliferate. (Choose any number of permanents and/or
//! players, then give each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 2d7bce64ddba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExperimentalAugury
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig(you(), 3, taken_into_hand(1), LibraryOrder::Any),
        Effect::Proliferate,
    ]))])
    .card();
