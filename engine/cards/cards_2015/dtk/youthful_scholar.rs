// Generated from the card store by `just card header`: notes go below the end marker.
//! Youthful Scholar {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature dies, draw two cards.
// End of the generated card header.
// Provisional (unread dfc53f3abe16, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouthfulScholar
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 2))])
    .card();
