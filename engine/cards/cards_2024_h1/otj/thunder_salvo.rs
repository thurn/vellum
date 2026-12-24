// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Salvo {1}{R}
//! Instant
//!
//! Thunder Salvo deals X damage to target creature, where X is 2 plus the number of other spells
//! you've cast this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderSalvo
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(2, &Amount::OTHER_SPELLS_CAST),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
