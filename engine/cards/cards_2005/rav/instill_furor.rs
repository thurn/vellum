// Generated from the card store by `just card header`: notes go below the end marker.
//! Instill Furor {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "At the beginning of your end step, sacrifice this creature unless it
//! attacked this turn."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InstillFuror
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_then(
            Condition::Not(&Condition::Is(this(), Filter::AttackedThisTurn)),
            &sacrifice(this()),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
