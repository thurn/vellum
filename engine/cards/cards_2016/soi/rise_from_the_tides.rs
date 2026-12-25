// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise from the Tides {5}{U}
//! Sorcery
//!
//! Create a tapped 2/2 black Zombie creature token for each instant and sorcery card in your
//! graveyard.
// End of the generated card header.
// Provisional (unread 364ca27d0b55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rise from the Tides
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::RiseFromTheTides
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &ZOMBIE,
        Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )),
        Arrival::TAPPED,
    ))])
    .card()
    .creating(&[&ZOMBIE]);
