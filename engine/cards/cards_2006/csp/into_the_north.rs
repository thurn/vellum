// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the North {1}{G}
//! Sorcery
//!
//! Search your library for a snow land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 4108c00abed7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheNorth
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::SNOW),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
