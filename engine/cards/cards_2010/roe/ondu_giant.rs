// Generated from the card store by `just card header`: notes go below the end marker.
//! Ondu Giant {3}{G}
//! Creature — Giant Druid, 2/4
//!
//! When this creature enters, you may search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread f82ff50da97f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnduGiant
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
    ))])
    .card();
