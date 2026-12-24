// Generated from the card store by `just card header`: notes go below the end marker.
//! Natural Connection {2}{G}
//! Instant
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 3daff4cd6a82, rulings, ui): `just set debt` says what is left to settle.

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
