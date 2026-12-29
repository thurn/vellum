// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander's Insignia {2}{W}{W}
//! Enchantment
//!
//! Creatures you control get +1/+1 for each time you've cast your commander from the command zone
//! this game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMMANDER_CASTS: Amount = Amount::CommanderCasts(Players::You);

pub static CARD: CardDef = Printed::CommandersInsignia
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature_you_control()),
        condition: None,
        modifications: &[Modification::plus_pt_by(&COMMANDER_CASTS, &COMMANDER_CASTS)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
