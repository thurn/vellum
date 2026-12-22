// Generated from the card store by `just card header`: notes go below the end marker.
//! Shared Roots {1}{G}
//! Sorcery — Lesson
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft 5d5373277ef6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharedRoots
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
