// Generated from the card store by `just card header`: notes go below the end marker.
//! Sell-Sword Brute {1}{R}
//! Creature — Human Mercenary, 2/2
//!
//! When this creature dies, it deals 2 damage to you.
// End of the generated card header.
// Provisional (unread d93238277946, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SellSwordBrute
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&deal_damage_to(you(), 2))])
    .card();
