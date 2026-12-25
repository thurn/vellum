// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocky Tar Pit
//! Land
//!
//! This land enters tapped.
//! {T}, Sacrifice this land: Search your library for a Swamp or Mountain card, put it onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread ff5ba2555a9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockyTarPit
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Subtype(Subtype::Mountain),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
