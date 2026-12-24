// Generated from the card store by `just card header`: notes go below the end marker.
//! Mountain Valley
//! Land
//!
//! This land enters tapped.
//! {T}, Sacrifice this land: Search your library for a Mountain or Forest card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread b9f4c0b7aaa8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MountainValley
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Subtype(Subtype::Forest),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
