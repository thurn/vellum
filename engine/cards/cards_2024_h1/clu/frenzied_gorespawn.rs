// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Gorespawn {3}{B}{R}
//! Creature — Horror, 4/4
//!
//! When this creature enters, for each opponent, goad target creature that player controls. (Until
//! your next turn, those creatures attack each combat if able and attack a player other than you if
//! able.)
//! Whenever one or more creatures attack one of your opponents, those creatures gain menace until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedGorespawn
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature().one_for_each_opponent())
            .effect(&goad(target())),
        Ability::triggered(&const { Trigger::attack_group_at_opponent(Filter::Any) }).effect(
            &modify(
                Objects::Carried,
                &[Modification::AddKeywords(Keywords::MENACE)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
