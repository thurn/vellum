// Generated from the card store by `just card header`: notes go below the end marker.
//! Anger of the Gods {1}{R}{R}
//! Sorcery
//!
//! Anger of the Gods deals 3 damage to each creature. If a creature dealt damage this way would die
//! this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngerOfTheGods
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: Amount::Fixed(3),
        },
        exile_instead_if_dies_this_turn(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
