// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirecat {4}
//! Artifact Creature — Cat, 4/3
//!
//! This creature can't attack or block if an enchantment is on the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wirecat
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::This),
        when: When::Never,
    })
    .only_if(&exists(&permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
