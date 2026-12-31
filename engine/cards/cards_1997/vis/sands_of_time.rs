// Generated from the card store by `just card header`: notes go below the end marker.
//! Sands of Time {4}
//! Artifact
//!
//! Each player skips their untap step.
//! At the beginning of each player's upkeep, that player simultaneously untaps each tapped
//! artifact, creature, and land they control and taps each untapped artifact, creature, and land
//! they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandsOfTime
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TakeStep(TurnStep::Untap),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &Effect::SwapTapped(permanents_controlled_by(
                &Players::ThatPlayer,
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
            )),
        ),
    ])
    .card();
