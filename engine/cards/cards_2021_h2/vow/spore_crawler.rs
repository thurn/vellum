// Generated from the card store by `just card header`: notes go below the end marker.
//! Spore Crawler {2}{G}
//! Creature — Fungus, 3/2
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread fdfcb6e266ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SporeCrawler
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
