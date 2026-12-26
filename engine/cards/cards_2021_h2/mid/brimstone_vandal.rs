// Generated from the card store by `just card header`: notes go below the end marker.
//! Brimstone Vandal {2}{R}
//! Creature — Devil, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! If it's neither day nor night, it becomes day as this creature enters.
//! Whenever day becomes night or night becomes day, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrimstoneVandal
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
