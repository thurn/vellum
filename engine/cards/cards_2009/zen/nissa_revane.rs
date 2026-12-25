// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa Revane {2}{G}{G}
//! Legendary Planeswalker — Nissa, loyalty 2
//!
//! +1: Search your library for a card named Nissa's Chosen, put it onto the battlefield, then
//! shuffle.
//! +1: You gain 2 life for each Elf you control.
//! −7: Search your library for any number of Elf creature cards, put them onto the battlefield,
//! then shuffle.
// End of the generated card header.
// Provisional (unread 5a583809cae6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NissaRevane
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&search(
            you(),
            Filter::Named("Nissa's Chosen"),
            Found::OntoBattlefield,
        )),
        Ability::activated(Cost::loyalty(1)).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        }),
        Ability::activated(Cost::loyalty(-7)).effect(&Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Elf),
            ]),
            count: Amount::Fixed(u8::MAX),
            found: Found::OntoBattlefield,
        }),
    ])
    .card();
