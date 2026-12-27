// Generated from the card store by `just card header`: notes go below the end marker.
//! Headless Skaab {2}{U}
//! Creature — Zombie Warrior, 3/6
//!
//! As an additional cost to cast this spell, exile a creature card from your graveyard.
//! This creature enters tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeadlessSkaab
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, creature())])
    .card();
