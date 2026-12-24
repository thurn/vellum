// Generated from the card store by `just card header`: notes go below the end marker.
//! Hatching Plans {1}{U}
//! Enchantment
//!
//! When this enchantment is put into a graveyard from the battlefield, draw three cards.
// End of the generated card header.
// Provisional (unread c675a8cd56d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HatchingPlans
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 3))])
    .card();
