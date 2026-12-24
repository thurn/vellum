// Generated from the card store by `just card header`: notes go below the end marker.
//! Papercraft Decoy {2}
//! Artifact Creature — Frog, 2/1
//!
//! When this creature leaves the battlefield, you may pay {2}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 21a18aa4c140, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PapercraftDecoy
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
