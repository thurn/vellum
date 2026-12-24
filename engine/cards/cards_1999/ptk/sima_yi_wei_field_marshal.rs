// Generated from the card store by `just card header`: notes go below the end marker.
//! Sima Yi, Wei Field Marshal {5}{B}
//! Legendary Creature — Human Soldier, */4
//!
//! Sima Yi's power is equal to the number of Swamps you control.
// End of the generated card header.
// Provisional (unread ed544f309ec8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimaYiWeiFieldMarshal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
