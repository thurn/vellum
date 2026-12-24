// Generated from the card store by `just card header`: notes go below the end marker.
//! Fang-Druid Summoner {3}{G}
//! Creature — Ape Druid, 2/4
//!
//! Reach
//! When this creature enters, you may search your library and/or graveyard for a creature card with
//! no abilities, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangDruidSummoner
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::All(&[creature(), Filter::NoAbilities]),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .card();
