// Generated from the card store by `just card header`: notes go below the end marker.
//! Mongoose Lizard {4}{R}{R}
//! Creature — Mongoose Lizard, 5/6
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, it deals 1 damage to any target.
//! Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MongooseLizard
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Mountain)),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
