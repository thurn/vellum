// Generated from the card store by `just card header`: notes go below the end marker.
//! Maraxus of Keld {4}{R}{R}
//! Legendary Creature — Human Warrior, */*
//!
//! Maraxus's power and toughness are each equal to the number of untapped artifacts, creatures, and
//! lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UNTAPPED: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
        Filter::Types(Types::LAND),
    ]),
    Filter::Not(&Filter::Tapped),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::MaraxusOfKeld
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&UNTAPPED, &UNTAPPED)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
