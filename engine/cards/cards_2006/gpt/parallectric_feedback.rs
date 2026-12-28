// Generated from the card store by `just card header`: notes go below the end marker.
//! Parallectric Feedback {3}{R}
//! Instant
//!
//! Parallectric Feedback deals damage to target spell's controller equal to that spell's mana
//! value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParallectricFeedback
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, Filter::All(&[])))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(controller_of(target())),
            amount: Amount::ManaValue(target()),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
