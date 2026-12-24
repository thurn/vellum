// Generated from the card store by `just card header`: notes go below the end marker.
//! Bad River
//! Land
//!
//! This land enters tapped.
//! {T}, Sacrifice this land: Search your library for an Island or Swamp card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 9e593ea4ee1a, rulings, ui): `just set debt` says what is left to settle.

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
