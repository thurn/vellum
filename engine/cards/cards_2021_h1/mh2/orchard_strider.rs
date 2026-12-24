// Generated from the card store by `just card header`: notes go below the end marker.
//! Orchard Strider {4}{G}{G}
//! Creature — Treefolk, 6/4
//!
//! When this creature enters, create two Food tokens. (They're artifacts with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
//! Basic landcycling {1}{G} ({1}{G}, Discard this card: Search your library for a basic land card,
//! reveal it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 40a0b9726652, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::OrchardStrider
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 2)),
        Ability::typecycling(
            mana("{1}{G}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card()
    .creating(&[&FOOD]);
