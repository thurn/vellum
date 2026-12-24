// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Seer {2}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature dies, you may pay {1}{U}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 16b550c4516f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkSeer
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may_pay(you(), mana("{1}{U}")),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
