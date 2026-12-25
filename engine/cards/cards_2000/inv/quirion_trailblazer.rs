// Generated from the card store by `just card header`: notes go below the end marker.
//! Quirion Trailblazer {3}{G}
//! Creature — Elf Scout, 1/2
//!
//! When this creature enters, you may search your library for a basic land card, put that card onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 6c0d3c5c91d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuirionTrailblazer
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
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
