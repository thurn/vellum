// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn of Hope {1}{W}
//! Enchantment
//!
//! Whenever you gain life, you may pay {2}. If you do, draw a card.
//! {3}{W}: Create a 1/1 white Soldier creature token with lifelink.
// End of the generated card header.
// Provisional (unread acc7e0eb0172, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dawn of Hope
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::DawnOfHope
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
