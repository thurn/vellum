// Generated from the card store by `just card header`: notes go below the end marker.
//! Contempt {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature attacks, return it and this Aura to their owners' hands at end of
//! combat.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Contempt
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&delay_with(2, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&return_to_hand(Objects::And(
                &Objects::Carried,
                &Objects::This,
            ))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
