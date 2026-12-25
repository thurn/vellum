// Generated from the card store by `just card header`: notes go below the end marker.
//! Oversoul of Dusk {G/W}{G/W}{G/W}{G/W}{G/W}
//! Creature — Spirit Avatar, 5/5
//!
//! Protection from blue, from black, and from red
// End of the generated card header.
// Provisional (unread 4adc545acabd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OversoulOfDusk
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLUE.union(Colors::BLACK).union(Colors::RED),
        ))],
    })])
    .card();
