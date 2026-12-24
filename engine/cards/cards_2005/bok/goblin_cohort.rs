// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Cohort {R}
//! Creature — Goblin Warrior, 2/2
//!
//! This creature can't attack unless you've cast a creature spell this turn.
// End of the generated card header.
// Provisional (unread 995823b4bb10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinCohort
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: None,
        },
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::CastSpellThisTurn(
        Players::You,
        &Filter::Types(Types::CREATURE),
    )))])
    .card();
