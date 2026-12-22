// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the North {1}{G}
//! Sorcery
//!
//! Search your library for a snow land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft 4108c00abed7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
