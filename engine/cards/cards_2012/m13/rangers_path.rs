// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger's Path {3}{G}
//! Sorcery
//!
//! Search your library for up to two Forest cards, put them onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 9f514e7d438f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RangersPath
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Subtype(Subtype::Forest),
        count: Amount::Fixed(2),
        found: Found::OntoBattlefieldTapped,
    })])
    .card();
