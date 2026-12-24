// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Refugee {1}{R}{R}
//! Creature — Human Warrior, 3/2
//!
//! Protection from red
// End of the generated card header.
// Provisional (unread a85e16896d45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokRefugee
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
