// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechan Navigator {1}{U}
//! Artifact Creature — Robot Pilot, 2/1
//!
//! Whenever this creature becomes tapped, draw a card, then discard a card.
// End of the generated card header.
// Phase draft 18816df42a36: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MechanNavigator
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
