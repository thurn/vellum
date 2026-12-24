// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Wanderer {3}{G}
//! Creature — Elf Druid, 3/2
//!
//! When this creature enters, you may search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 87bfdee09aa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildWanderer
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
