// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Epiphany {4}{U}{U}
//! Sorcery
//!
//! Draw cards equal to the number of instant and sorcery cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosmicEpiphany
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )),
    })])
    .card();
