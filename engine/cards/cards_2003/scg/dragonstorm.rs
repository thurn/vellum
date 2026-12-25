// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonstorm {8}{R}
//! Sorcery
//!
//! Search your library for a Dragon permanent card, put it onto the battlefield, then shuffle.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.
// Provisional (unread 686ba33a6a1c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dragonstorm
    .abilities(&[
        Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Subtype(Subtype::Dragon),
            ]),
            Found::OntoBattlefield,
        )),
        Ability::storm(),
    ])
    .card();
