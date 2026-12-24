// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, Dreadhorde General {4}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 6
//!
//! Whenever a creature you control dies, draw a card.
//! +1: Create a 2/2 black Zombie creature token.
//! −4: Each player sacrifices two creatures of their choice.
//! −9: Each opponent chooses a permanent they control of each permanent type and sacrifices the
//! rest.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ZOMBIE: CardDef = Token::ZombieToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LilianaDreadhordeGeneral
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&draw(you(), 1)),
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::activated(Cost::loyalty(-4)).effect(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::CREATURE),
            2,
        )),
        Ability::activated(Cost::loyalty(-9)).effect(&keep_by_type_sacrifice_rest(
            Players::EachOpponent,
            Filter::Any,
            &[
                Types::ARTIFACT,
                Types::CREATURE,
                Types::ENCHANTMENT,
                Types::LAND,
                Types::PLANESWALKER,
                Types::BATTLE,
            ],
        )),
    ])
    .card()
    .creating(&[&ZOMBIE]);
