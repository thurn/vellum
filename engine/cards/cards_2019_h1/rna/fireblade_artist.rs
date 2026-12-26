// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireblade Artist {B}{R}
//! Creature — Human Shaman, 2/2
//!
//! Haste
//! At the beginning of your upkeep, you may sacrifice a creature. When you do, this creature deals
//! 2 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirebladeArtist
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
