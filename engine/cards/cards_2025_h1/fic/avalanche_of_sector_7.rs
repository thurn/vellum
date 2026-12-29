// Generated from the card store by `just card header`: notes go below the end marker.
//! Avalanche of Sector 7 {2}{R}
//! Legendary Creature — Human Rebel, */3
//!
//! Menace
//! Avalanche of Sector 7's power is equal to the number of artifacts your opponents control.
//! Whenever an opponent activates an ability of an artifact they control, Avalanche of Sector 7
//! deals 1 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvalancheOfSector7
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::EachOpponent),
            ]))))],
        }),
        Ability::triggered(&Trigger::activates_any_ability_of(
            each_opponent(),
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&deal_damage_to(that_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
