// Generated from the card store by `just card header`: notes go below the end marker.
//! Quandrix Cultivator {1}{G}{G/U}{U}
//! Creature — Turtle Druid, 3/4
//!
//! When this creature enters, you may search your library for a basic Forest or Island card, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuandrixCultivator
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Subtype(Subtype::Island),
                ]),
            ]),
            Found::OntoBattlefield,
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
