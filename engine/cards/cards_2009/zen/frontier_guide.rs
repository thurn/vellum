// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontier Guide {1}{G}
//! Creature — Elf Scout, 1/1
//!
//! {3}{G}, {T}: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Phase draft d77665a0f8df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontierGuide
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
