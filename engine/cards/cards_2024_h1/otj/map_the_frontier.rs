// Generated from the card store by `just card header`: notes go below the end marker.
//! Map the Frontier {3}{G}
//! Sorcery
//!
//! Search your library for up to two basic land cards and/or Desert cards, put them onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 74b512f702df, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MapTheFrontier
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Filter::Subtype(Subtype::Desert),
        ]),
        count: Amount::Fixed(2),
        found: Found::OntoBattlefieldTapped,
    })])
    .card();
