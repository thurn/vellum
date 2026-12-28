// Generated from the card store by `just card header`: notes go below the end marker.
//! Wicked Akuba {B}{B}
//! Creature — Spirit, 2/2
//!
//! {B}: Target player dealt damage by this creature this turn loses 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WickedAkuba
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .target(&TargetSpec::player_dealt_damage_by_this())
        .effect(&lose_life(target_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
