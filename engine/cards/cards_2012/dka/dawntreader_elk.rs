// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawntreader Elk {1}{G}
//! Creature — Elk, 2/2
//!
//! {G}, Sacrifice this creature: Search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft be340387de97: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawntreaderElk
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
