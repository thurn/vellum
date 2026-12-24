// Generated from the card store by `just card header`: notes go below the end marker.
//! Mental Journey {4}{U}{U}
//! Instant
//!
//! Draw three cards.
//! Basic landcycling {1}{U} ({1}{U}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 6666480a667b, rulings, ui): `just set debt` says what is left to settle.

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
