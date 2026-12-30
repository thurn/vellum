// Generated from the card store by `just card header`: notes go below the end marker.
//! Scouting Trek {1}{G}
//! Sorcery
//!
//! Search your library for any number of basic land cards, reveal those cards, then shuffle and put
//! them on top.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::ScoutingTrek
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: BASIC_LAND,
        count: Amount::Fixed(u8::MAX),
        found: Found::RevealOnTopAfterShuffle,
    })])
    .card();
