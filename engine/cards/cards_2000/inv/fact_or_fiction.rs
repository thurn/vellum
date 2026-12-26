// Generated from the card store by `just card header`: notes go below the end marker.
//! Fact or Fiction {3}{U}
//! Instant
//!
//! Reveal the top five cards of your library. An opponent separates those cards into two piles. Put
//! one pile into your hand and the other into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FactOrFiction
    .abilities(&[Ability::spell().effect(&dig_looking(
        you(),
        Amount::Fixed(5),
        Taken::OpponentSeparatesPiles,
        LibraryRest::Graveyard,
    ))])
    .card();
