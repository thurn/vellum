// Generated from the card store by `just card header`: notes go below the end marker.
//! Devour Flesh {1}{B}
//! Instant
//!
//! Target player sacrifices a creature of their choice, then gains life equal to that creature's
//! toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevourFlesh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), creature(), 1),
            Effect::GainLife {
                player: target_player(),
                amount: Amount::Toughness(Objects::Sacrificed),
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
