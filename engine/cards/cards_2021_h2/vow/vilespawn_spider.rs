// Generated from the card store by `just card header`: notes go below the end marker.
//! Vilespawn Spider {G}{U}
//! Creature — Spider, 2/3
//!
//! Reach
//! At the beginning of your upkeep, mill a card. (Put the top card of your library into your
//! graveyard.)
//! {2}{G}{U}, {T}, Sacrifice this creature: Create a 1/1 green Insect creature token for each
//! creature card in your graveyard. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 24abecf431e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vilespawn Spider
static INSECT: CardDef = Token::InsectTokenG11.card();

pub static CARD: CardDef = Printed::VilespawnSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&mill(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}{G}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .effect(&create_tokens_arriving(
            you(),
            &INSECT,
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&INSECT]);
