// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Expedition {4}{G}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Search your library for up to two basic land cards, put them onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Phase draft 6cded38d2f13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NissasExpedition
    .keywords(Keywords::CONVOKE)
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
