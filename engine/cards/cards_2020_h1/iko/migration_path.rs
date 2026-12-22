// Generated from the card store by `just card header`: notes go below the end marker.
//! Migration Path {3}{G}
//! Sorcery
//!
//! Search your library for up to two basic land cards, put them onto the battlefield tapped, then
//! shuffle.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 47f0cf0df1e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MigrationPath
    .abilities(&[
        Ability::spell().effect(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
