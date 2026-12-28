// Generated from the card store by `just card header`: notes go below the end marker.
//! Browbeat {2}{R}
//! Sorcery
//!
//! Any player may have Browbeat deal 5 damage to them. If no one does, target player draws three
//! cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Browbeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&first_willing(
            each_player(),
            &deal_damage_to(Players::ThatPlayer, 5),
            &draw(target_player(), 3),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
