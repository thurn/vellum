// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexhaven Invigorator {G}{G}{G}{G}
//! Creature — Chimera Horror, 6/6
//!
//! Vigilance
//! Whenever this creature is dealt damage, you may search your library for up to that many land
//! cards, put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 7d049bd44af4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexhavenInvigorator
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&may(
        you(),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Types(Types::LAND),
            count: Amount::Carried,
            found: Found::OntoBattlefieldTapped,
        },
    ))])
    .card();
