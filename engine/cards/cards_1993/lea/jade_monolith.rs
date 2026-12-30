// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Monolith {4}
//! Artifact
//!
//! {1}: The next time a source of your choice would deal damage to target creature this turn, that
//! source deals that damage to you instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadeMonolith
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::creature())
        .effect(&redirect_next_event_from_chosen_source_to_target(
            Recipients::Players(Players::You),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
