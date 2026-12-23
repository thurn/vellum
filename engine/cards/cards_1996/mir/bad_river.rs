// Generated from the card store by `just card header`: notes go below the end marker.
//! Bad River
//! Land
//!
//! This land enters tapped.
//! {T}, Sacrifice this land: Search your library for an Island or Swamp card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Phase draft 9e593ea4ee1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BadRiver
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Island),
                Filter::Subtype(Subtype::Swamp),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
