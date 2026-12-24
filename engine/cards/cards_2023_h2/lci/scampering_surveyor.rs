// Generated from the card store by `just card header`: notes go below the end marker.
//! Scampering Surveyor {4}
//! Artifact Creature — Gnome, 3/2
//!
//! When this creature enters, search your library for a basic land card or Cave card, put it onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft eb49ea181c9c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScamperingSurveyor
    .abilities(&[when_enters(&search(
        you(),
        Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Filter::Subtype(Subtype::Cave),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
