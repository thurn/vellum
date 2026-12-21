// Generated from the card store by `just card header`: notes go below the end marker.
//! Beneath the Sands {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 6dbd6e29b920: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeneathTheSands
    .abilities(&[
        Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
