// Generated from the card store by `just card header`: notes go below the end marker.
//! Lunar Hatchling {4}{G}{U}
//! Creature — Alien Beast, 6/6
//!
//! Flying, trample
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
//! Escape—{4}{G}{U}, Exile a land you control, Exile five other cards from your graveyard. (You may
//! cast this card from your graveyard for its escape cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LunarHatchling
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{4}{G}{U}"),
        parts: &[
            CostPart::exile(
                1,
                Zone::Battlefield,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ),
            CostPart::exile_other(5, Zone::Graveyard, Filter::Any),
        ],
    }])
    .card();
