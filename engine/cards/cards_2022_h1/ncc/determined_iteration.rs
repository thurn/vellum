// Generated from the card store by `just card header`: notes go below the end marker.
//! Determined Iteration {1}{R}
//! Enchantment
//!
//! At the beginning of combat on your turn, populate. The token created this way gains haste.
//! Sacrifice it at the beginning of the next end step. (To populate, create a token that's a copy
//! of a creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeterminedIteration
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                populate(),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "populates a creature token with haste and sacrifices the copy at end step",
    )
    .battlefield(P0, &[Card::DeterminedIteration])
    .permanents(P0, &[Permanent::token("Soldier Token").sick()])
    .library(P0, &[Card::RaiseTheAlarm])
    .interaction(&[Card::RaiseTheAlarm, "Soldier Token"])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Resolve,
        ME.controls("Soldier Token", 2),
        ME.passes(),
        ME.attacks_with("Soldier Token"),
        advance_to(1, TurnStep::End),
        THEM.life(19),
        Resolve,
        ME.controls("Soldier Token", 1),
    ])];
}
