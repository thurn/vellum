// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion Loyalty {6}{W}{W}
//! Enchantment
//!
//! Creatures you control have myriad. (Whenever a creature with myriad attacks, for each opponent
//! other than defending player, you may create a token copy that's tapped and attacking that player
//! or a planeswalker they control. Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegionLoyalty
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature_you_control()),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::myriad()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
