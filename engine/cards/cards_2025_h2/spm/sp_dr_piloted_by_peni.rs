// Generated from the card store by `just card header`: notes go below the end marker.
//! SP//dr, Piloted by Peni {3}{W}{U}
//! Legendary Artifact Creature — Spider Hero, 4/4
//!
//! Vigilance
//! When SP//dr enters, put a +1/+1 counter on target creature.
//! Whenever a modified creature you control deals combat damage to a player, draw a card.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SpDrPilotedByPeni
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
