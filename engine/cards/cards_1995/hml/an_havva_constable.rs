// Generated from the card store by `just card header`: notes go below the end marker.
//! An-Havva Constable {1}{G}{G}
//! Creature — Human, 2/1+*
//!
//! An-Havva Constable's toughness is equal to 1 plus the number of green creatures on the
//! battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnHavvaConstable
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[toughness_is(&Amount::Plus(
            1,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InZone(Zone::Battlefield),
                Filter::Colors(Colors::GREEN),
            ]))),
        ))],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
