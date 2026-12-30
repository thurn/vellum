// Generated from the card store by `just card header`: notes go below the end marker.
//! General's Regalia {3}
//! Artifact
//!
//! {3}: The next time a source of your choice would deal damage to you this turn, that damage is
//! dealt to target creature you control instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeneralsRegalia
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&redirect_next_event_from_chosen_source(
            Recipients::Permanents(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
