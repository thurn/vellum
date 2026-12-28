// Generated from the card store by `just card header`: notes go below the end marker.
//! Biorhythm {6}{G}{G}
//! Sorcery
//!
//! Each player's life total becomes the number of creatures they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Players;

pub static CARD: CardDef = Printed::Biorhythm
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &set_life(
            that_player(),
            Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, creature())),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
