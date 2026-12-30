// Generated from the card store by `just card header`: notes go below the end marker.
//! Aragorn, Hornburg Hero {1}{R}{G}{W}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Attacking creatures you control have first strike and renown 1. (When a creature with renown 1
//! deals combat damage to a player, if it isn't renowned, put a +1/+1 counter on it and it becomes
//! renowned.)
//! Whenever a renowned creature you control deals combat damage to a player, double the number of
//! +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const RENOWNED_CONNECTS: Trigger = Trigger::deals_damage(
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Renowned,
        yours(),
    ])),
    Dealing::Combat,
    DealtTo::Player,
);

pub static CARD: CardDef = Printed::AragornHornburgHero
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Attacking, yours()])),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(&RENOWNED_CONNECTS)
            .effect(&double_counters(that_card(), CounterKind::PlusOne)),
    ])
    .grants(&[Ability::renown(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
