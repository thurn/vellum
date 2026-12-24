// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk, Primal Hunter {2}{G}{G}{G}
//! Legendary Planeswalker — Garruk, loyalty 3
//!
//! +1: Create a 3/3 green Beast creature token.
//! −3: Draw cards equal to the greatest power among creatures you control.
//! −6: Create a 6/6 green Wurm creature token for each land you control.
// End of the generated card header.
// Provisional (unread c904191cf5c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Garruk, Primal Hunter
static BEAST: CardDef = Token::BeastToken.card();
static WURM: CardDef = Token::WurmToken.card();

pub static CARD: CardDef = Printed::GarrukPrimalHunter
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &BEAST, 1)),
        Ability::activated(Cost::loyalty(-3)).effect(&Effect::Draw {
            player: you(),
            count: Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ),
        }),
        Ability::activated(Cost::loyalty(-6)).effect(&create_tokens_arriving(
            you(),
            &WURM,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&BEAST, &WURM]);
