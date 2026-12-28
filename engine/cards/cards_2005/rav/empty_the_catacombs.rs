// Generated from the card store by `just card header`: notes go below the end marker.
//! Empty the Catacombs {3}{B}
//! Sorcery
//!
//! Each player returns all creature cards from their graveyard to their hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmptyTheCatacombs
    .abilities(&[Ability::spell().effect(&return_to_hand(cards_in(
        Zone::Graveyard,
        &each_player(),
        Filter::Types(Types::CREATURE),
    )))])
    .card();
