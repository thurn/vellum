// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Connection {2}{G}
//! Instant
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft 3daff4cd6a82: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturalConnection
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
