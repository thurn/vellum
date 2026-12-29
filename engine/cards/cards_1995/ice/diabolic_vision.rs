// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Vision {U}{B}
//! Sorcery
//!
//! Look at the top five cards of your library. Put one of them into your hand and the rest on top
//! of your library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiabolicVision
    .abilities(&[Ability::spell().effect(&dig_looking(
        you(),
        Amount::Fixed(5),
        taken_into_hand(1),
        LibraryRest::Top,
    ))])
    .card();
