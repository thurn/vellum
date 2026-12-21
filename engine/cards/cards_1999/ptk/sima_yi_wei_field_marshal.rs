// Generated from the card store by `just card header`: notes go below the end marker.
//! Sima Yi, Wei Field Marshal {5}{B}
//! Legendary Creature — Human Soldier, */4
//!
//! Sima Yi's power is equal to the number of Swamps you control.
// End of the generated card header.
// Phase draft ed544f309ec8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
