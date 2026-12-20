// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Seer {2}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature dies, you may pay {1}{U}. If you do, draw a card.
// End of the generated card header.
// Phase draft 16b550c4516f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkSeer
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may_pay(you(), mana("{1}{U}")),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
