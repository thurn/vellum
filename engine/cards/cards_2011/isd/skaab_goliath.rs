// Generated from the card store by `just card header`: notes go below the end marker.
//! Skaab Goliath {5}{U}
//! Creature — Zombie Giant, 6/9
//!
//! As an additional cost to cast this spell, exile two creature cards from your graveyard.
//! Trample
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkaabGoliath
    .additional_cost(&[CostPart::exile(2, Zone::Graveyard, creature())])
    .keywords(Keywords::TRAMPLE)
    .card();
