// Generated from the card store by `just card header`: notes go below the end marker.
//! Reshape the Earth {6}{G}{G}{G}
//! Sorcery
//!
//! Search your library for up to ten land cards, put them onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (unread a39123d40f43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReshapeTheEarth
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::LAND),
        count: Amount::Fixed(10),
        found: Found::OntoBattlefieldTapped,
    })])
    .card();
