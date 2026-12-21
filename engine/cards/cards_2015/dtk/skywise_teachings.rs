// Generated from the card store by `just card header`: notes go below the end marker.
//! Skywise Teachings {3}{U}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, you may pay {1}{U}. If you do, create a 2/2 blue Djinn
//! Monk creature token with flying.
// End of the generated card header.
// Phase draft 6058ae7b566d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Skywise Teachings
static DJINN_MONK: CardDef = Token::DjinnMonkToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SkywiseTeachings
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            may_pay(you(), mana("{1}{U}")),
            if_then(if_you_do(), &create_tokens(you(), &DJINN_MONK, 1)),
        ])),
    ])
    .card()
    .creating(&[&DJINN_MONK]);
