// Generated from the card store by `just card header`: notes go below the end marker.
//! Exultant Cultist {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread f5dd2cae156f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExultantCultist
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
