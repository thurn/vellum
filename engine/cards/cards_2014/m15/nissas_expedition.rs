// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Expedition {4}{G}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Search your library for up to two basic land cards, put them onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 6cded38d2f13, rulings, ui): `just set debt` says what is left to settle.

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
