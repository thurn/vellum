// Generated from the card store by `just card header`: notes go below the end marker.
//! Skull Rend {3}{B}{R}
//! Sorcery
//!
//! Skull Rend deals 2 damage to each opponent. Those players each discard two cards at random.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullRend
    .abilities(&[Ability::spell().effect(&sequence(&[
        deal_damage_to(Players::EachOpponent, 2),
        Effect::DiscardAtRandom {
            player: Players::EachOpponent,
            count: Amount::Fixed(2),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
