// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow Villiers {2}{W}
//! Legendary Creature — Human Rebel Monk, */3
//!
//! Vigilance
//! Snow Villiers's power is equal to the number of creatures you control.
// End of the generated card header.
// Provisional (unread 53cd709ac8c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowVilliers
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
