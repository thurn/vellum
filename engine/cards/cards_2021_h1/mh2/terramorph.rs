// Generated from the card store by `just card header`: notes go below the end marker.
//! Terramorph {3}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield, then shuffle.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread f64a27243ee1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Terramorph
    .abilities(&[
        Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefield,
        )),
        Ability::rebound(),
    ])
    .card();
