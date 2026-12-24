// Generated from the card store by `just card header`: notes go below the end marker.
//! Roiling Regrowth {2}{G}
//! Instant
//!
//! Sacrifice a land. Search your library for up to two basic land cards, put them onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread d5c7d087da71, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoilingRegrowth
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
        Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        },
    ]))])
    .card();
