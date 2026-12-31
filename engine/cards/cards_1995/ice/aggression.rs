// Generated from the card store by `just card header`: notes go below the end marker.
//! Aggression {2}{R}
//! Enchantment — Aura
//!
//! Enchant non-Wall creature
//! Enchanted creature has first strike and trample.
//! At the beginning of the end step of enchanted creature's controller, destroy that creature if it
//! didn't attack this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aggression
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Wall)),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::FIRST_STRIKE.union(Keywords::TRAMPLE),
            )],
        }),
        Ability::triggered(&Trigger::step_of_the_host(TurnStep::End)).effect(&if_then(
            Condition::Not(&Condition::Is(
                Objects::TriggeredOn,
                Filter::AttackedThisTurn,
            )),
            &destroy(Objects::TriggeredOn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
