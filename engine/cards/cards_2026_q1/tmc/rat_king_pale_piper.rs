// Generated from the card store by `just card header`: notes go below the end marker.
//! Rat King, Pale Piper {3}{B}
//! Legendary Creature — Rat Avatar, 3/3
//!
//! Menace
//! Whenever Rat King or another nontoken creature you control leaves the battlefield, create a 1/1
//! black Rat creature token.
//! {2}, Sacrifice a token: Draw a card.
// End of the generated card header.
// Provisional (unread 85224fd0337c, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rat King, Pale Piper
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef = Printed::RatKingPalePiper
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &RAT, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::sacrifice(Filter::Token)]))
            .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&RAT]);
