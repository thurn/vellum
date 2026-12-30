// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Burst {X}{R}
//! Sorcery
//!
//! Lava Burst deals X damage to any target. If Lava Burst would deal damage to a creature, that
//! damage can't be prevented or dealt instead to another permanent or player.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LavaBurst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamageUnstoppable {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
