// Generated from the card store by `just card header`: notes go below the end marker.
//! Hobbit Hole
//! Land
//!
//! {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
//! Halflingcycling {4} ({4}, Discard this card: Search your library for a Halfling card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HobbitHole
    .abilities(&[
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::typecycling(
            mana("{4}"),
            &typecycling_search(Filter::Subtype(Subtype::Halfling)),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
