// Generated from the card store by `just card header`: notes go below the end marker.
//! Owlin Shieldmage {3}{W}{B}
//! Creature — Bird Warlock, 3/3
//!
//! Flying
//! Ward—Pay 3 life. (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays 3 life.)
// End of the generated card header.
// Provisional (unread 3291a0c6cfc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OwlinShieldmage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::ward(Cost::of_parts(&[CostPart::Life(3)]))])
    .card();
