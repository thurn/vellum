// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblinslide {2}{R}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, you may pay {1}. If you do, create a 1/1 red Goblin
//! creature token with haste.
// End of the generated card header.
// Provisional (unread 0e5d84935ffd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Goblinslide
static GOBLIN: CardDef = Token::GoblinToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::Goblinslide
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &create_tokens(you(), &GOBLIN, 1)),
        ])),
    ])
    .card()
    .creating(&[&GOBLIN]);
