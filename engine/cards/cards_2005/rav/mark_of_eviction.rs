// Generated from the card store by `just card header`: notes go below the end marker.
//! Mark of Eviction {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, return enchanted creature and all Auras attached to that
//! creature to their owners' hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkOfEviction
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&return_to_hand(
            Objects::And(
                &Objects::AttachedTo,
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::AttachedTo),
                ])),
            ),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
