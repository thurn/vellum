// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Driller {3}{R}
//! Creature — Dwarf, 2/2
//!
//! {T}: Destroy target land unless its controller has this creature deal 2 damage to them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenDriller
    .abilities(&[Ability::activated(Cost::part(&CostPart::TAP))
        .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
        .effect(&first_willing(
            controller_of(target()),
            &deal_damage_to(Players::ThatPlayer, 2),
            &destroy(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
