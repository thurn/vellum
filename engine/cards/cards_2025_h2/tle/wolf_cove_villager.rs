// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolf Cove Villager {W}
//! Creature — Human Peasant, 2/2
//!
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread ae013c528576, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfCoveVillager
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
