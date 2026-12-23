// Generated from the card store by `just card header`: notes go below the end marker.
//! Flood Plain
//! Land
//!
//! This land enters tapped.
//! {T}, Sacrifice this land: Search your library for a Plains or Island card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Phase draft 48d44591ef8b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloodPlain
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Subtype(Subtype::Island),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
