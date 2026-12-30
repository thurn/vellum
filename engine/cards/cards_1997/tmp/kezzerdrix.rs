// Generated from the card store by `just card header`: notes go below the end marker.
//! Kezzerdrix {2}{B}{B}
//! Creature — Rabbit Beast, 4/4
//!
//! First strike
//! At the beginning of your upkeep, if your opponents control no creatures, this creature deals 4
//! damage to you.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Your opponents control no creatures".
const NO_OPPOSING_CREATURES: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]),
    }),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::Kezzerdrix
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&NO_OPPOSING_CREATURES)
            .effect(&deal_damage_to(you(), 4)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KEZZERDRIX: &str = Card::Kezzerdrix;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Kezzerdrix deals damage while only its controller has creatures")
            .battlefield(P0, &[KEZZERDRIX, Prop::Vanilla])
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[advance_to(3, TurnStep::Upkeep), Resolve, ME.life(16)]),
        Scenario::new("Kezzerdrix is quiet while an opponent has a creature")
            .battlefield(P0, &[KEZZERDRIX])
            .battlefield(P1, &[Prop::Vanilla])
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[advance_to(3, TurnStep::Upkeep), stack(0), ME.life(20)]),
    ];
}
