// Generated from the card store by `just card header`: notes go below the end marker.
//! Many Partings {G}
//! Sorcery
//!
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
//! Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 52b359f74d1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::ManyPartings
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ),
        create_tokens(you(), &FOOD, 1),
    ]))])
    .card()
    .creating(&[&FOOD]);
