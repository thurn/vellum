// Generated from the card store by `just card header`: notes go below the end marker.
//! Mental Journey {4}{U}{U}
//! Instant
//!
//! Draw three cards.
//! Basic landcycling {1}{U} ({1}{U}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 6666480a667b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MentalJourney
    .abilities(&[
        Ability::spell().effect(&draw(you(), 3)),
        Ability::typecycling(
            mana("{1}{U}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
