// Generated from the card store by `just card header`: notes go below the end marker.
//! Trudge Garden {2}{G}
//! Enchantment
//!
//! Whenever you gain life, you may pay {2}. If you do, create a 4/4 green Fungus Beast creature
//! token with trample.
// End of the generated card header.
// Phase draft e3f249c2a386: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Trudge Garden
static FUNGUS_BEAST: CardDef = Token::FungusBeastToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::TrudgeGarden
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &create_tokens(you(), &FUNGUS_BEAST, 1)),
        ])),
    ])
    .card()
    .creating(&[&FUNGUS_BEAST]);
