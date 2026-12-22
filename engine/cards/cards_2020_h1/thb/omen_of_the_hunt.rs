// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen of the Hunt {2}{G}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, you may search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
//! {2}{G}, Sacrifice this enchantment: Scry 2.
// End of the generated card header.
// Phase draft b9c5da18f0a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmenOfTheHunt
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        )),
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::SACRIFICE]))
            .effect(&scry(you(), 2)),
    ])
    .card();
