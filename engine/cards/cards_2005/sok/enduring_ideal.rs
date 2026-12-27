// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Ideal {5}{W}{W}
//! Sorcery
//!
//! Search your library for an enchantment card, put it onto the battlefield, then shuffle.
//! Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps,
//! copy this spell except for its epic ability.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnduringIdeal
    .abilities(&[
        Ability::spell().effect(&search(
            you(),
            Filter::Types(Types::ENCHANTMENT),
            Found::OntoBattlefield,
        )),
        Ability::epic(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
