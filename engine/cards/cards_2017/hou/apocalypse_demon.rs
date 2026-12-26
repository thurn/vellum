// Generated from the card store by `just card header`: notes go below the end marker.
//! Apocalypse Demon {4}{B}{B}
//! Creature — Demon, */*
//!
//! Flying
//! Apocalypse Demon's power and toughness are each equal to the number of cards in your graveyard.
//! At the beginning of your upkeep, tap this creature unless you sacrifice another creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApocalypseDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&graveyard_of(&Players::You)),
                &Amount::Count(&graveyard_of(&Players::You)),
            )],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))]),
            ),
            if_then(Condition::Not(&Condition::Did), &Effect::Tap(this())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
