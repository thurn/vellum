// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorosh, the Hunter {3}{B}{G}{U}
//! Legendary Creature — Dragon, 6/6
//!
//! Flying
//! Whenever Vorosh deals combat damage to a player, you may pay {2}{G}. If you do, put six +1/+1
//! counters on Vorosh.
// End of the generated card header.
// Phase draft 1d8202e24118: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoroshTheHunter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{2}{G}")),
            if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 6)),
        ])),
    ])
    .card();
