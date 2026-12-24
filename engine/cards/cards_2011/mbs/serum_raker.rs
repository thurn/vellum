// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum Raker {2}{U}{U}
//! Creature — Phyrexian Drake, 3/2
//!
//! Flying
//! When this creature dies, each player discards a card.
// End of the generated card header.
// Provisional (unread c24b52d27115, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumRaker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&discard(each_player(), 1))])
    .card();
