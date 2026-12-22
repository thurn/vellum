// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Vegetation {3}{G}
//! Sorcery
//!
//! Search your library for up to two basic land cards, put them onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Phase draft 6af7cea3e9e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveVegetation
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Fixed(2),
        found: Found::OntoBattlefieldTapped,
    })])
    .card();
