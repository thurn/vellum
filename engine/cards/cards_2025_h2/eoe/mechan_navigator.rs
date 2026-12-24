// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechan Navigator {1}{U}
//! Artifact Creature — Robot Pilot, 2/1
//!
//! Whenever this creature becomes tapped, draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 18816df42a36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MechanNavigator
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
