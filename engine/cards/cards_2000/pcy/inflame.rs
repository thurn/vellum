// Generated from the card store by `just card header`: notes go below the end marker.
//! Inflame {R}
//! Instant
//!
//! Inflame deals 2 damage to each creature dealt damage this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Inflame
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::DealtDamageThisTurn,
        ]))),
        amount: Amount::Fixed(2),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
