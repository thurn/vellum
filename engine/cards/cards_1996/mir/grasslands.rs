// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasslands
//! Land
//!
//! This land enters tapped.
//! {T}, Sacrifice this land: Search your library for a Forest or Plains card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread d42f7c816690, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grasslands
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Subtype(Subtype::Plains),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
