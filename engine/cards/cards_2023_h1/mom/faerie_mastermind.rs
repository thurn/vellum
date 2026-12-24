// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Mastermind {1}{U}
//! Creature — Faerie Rogue, 2/1
//!
//! Flash
//! Flying
//! Whenever an opponent draws their second card each turn, you draw a card.
//! {3}{U}: Each player draws a card.
// End of the generated card header.
// Provisional (unread bf1970d725b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieMastermind
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::EachOpponent, 2) })
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&draw(each_player(), 1)),
    ])
    .card();
