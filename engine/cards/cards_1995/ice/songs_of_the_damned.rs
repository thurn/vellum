// Generated from the card store by `just card header`: notes go below the end marker.
//! Songs of the Damned {B}
//! Instant
//!
//! Add {B} for each creature card in your graveyard.
// End of the generated card header.
// Provisional (unread 9edf9d4d213c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SongsOfTheDamned
    .abilities(&[Ability::spell().effect(&add_mana_of_kind(
        you(),
        ManaColor::Black,
        Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        )),
    ))])
    .card();
