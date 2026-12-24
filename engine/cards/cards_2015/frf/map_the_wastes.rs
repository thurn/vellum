// Generated from the card store by `just card header`: notes go below the end marker.
//! Map the Wastes {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! Bolster 1. (Choose a creature with the least toughness among creatures you control and put a
//! +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 4299580d89bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MapTheWastes
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
        bolster(1),
    ]))])
    .card();
