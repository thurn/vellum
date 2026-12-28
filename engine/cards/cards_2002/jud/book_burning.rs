// Generated from the card store by `just card header`: notes go below the end marker.
//! Book Burning {1}{R}
//! Sorcery
//!
//! Any player may have Book Burning deal 6 damage to them. If no one does, target player mills six
//! cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BookBurning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&first_willing(
            each_player(),
            &deal_damage_to(Players::ThatPlayer, 6),
            &mill(target_player(), 6),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
