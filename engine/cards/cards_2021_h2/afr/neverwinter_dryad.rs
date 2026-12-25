// Generated from the card store by `just card header`: notes go below the end marker.
//! Neverwinter Dryad {G}
//! Creature — Dryad, 1/1
//!
//! {2}, Sacrifice this creature: Search your library for a basic Forest card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 6843ddf29df3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeverwinterDryad
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
