// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakmor Sorceress {5}{B}
//! Creature — Human Wizard Sorcerer, */4
//!
//! Dakmor Sorceress's power is equal to the number of Swamps you control.
// End of the generated card header.
// Provisional (unread faee0dbeb559, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakmorSorceress
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
