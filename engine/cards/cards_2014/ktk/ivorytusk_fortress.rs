// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivorytusk Fortress {2}{W}{B}{G}
//! Creature — Elephant, 5/7
//!
//! Untap each creature you control with a +1/+1 counter on it during each other player's untap
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvorytuskFortress
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapDuringUntapStepOf {
            objects: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            players: Players::EachOpponent,
        },
        when: When::AsUsual,
    })])
    .card();
