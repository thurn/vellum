// Generated from the card store by `just card header`: notes go below the end marker.
//! Growth Spasm {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! Create a 0/1 colorless Eldrazi Spawn creature token. It has "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (unread fb5bbafae5dd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::GrowthSpasm
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
        create_tokens(you(), &ELDRAZI_SPAWN, 1),
    ]))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
