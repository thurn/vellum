// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Memory Adept {3}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 4
//!
//! +1: Draw a card. Target player mills a card.
//! 0: Target player mills ten cards.
//! −7: Any number of target players each draw twenty cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaceMemoryAdept
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::player())
            .effect(&sequence(&[draw(you(), 1), mill(target_player(), 1)])),
        Ability::activated(Cost::loyalty(0))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 10)),
        Ability::activated(Cost::loyalty(-7))
            .target(&TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any))
            .effect(&draw(target_player(), 20)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
