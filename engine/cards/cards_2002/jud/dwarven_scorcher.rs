// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Scorcher {R}
//! Creature — Dwarf, 1/1
//!
//! Sacrifice this creature: This creature deals 1 damage to target creature unless that creature's
//! controller has this creature deal 2 damage to them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenScorcher
    .abilities(&[Ability::activated(Cost::part(&CostPart::SACRIFICE))
        .target(&TargetSpec::creature())
        .effect(&first_willing(
            controller_of(target()),
            &deal_damage_to(Players::ThatPlayer, 2),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
