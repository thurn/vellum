// Generated from the card store by `just card header`: notes go below the end marker.
//! Farhaven Elf {2}{G}
//! Creature — Elf Druid, 1/1
//!
//! When this creature enters, you may search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft 6eb631b8d045: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarhavenElf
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
