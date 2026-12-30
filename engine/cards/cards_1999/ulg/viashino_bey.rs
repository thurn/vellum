// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Bey {2}{R}{R}
//! Creature — Lizard, 4/3
//!
//! If this creature attacks, all creatures you control attack if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoBey
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AllAttackIfThisDoes,
        when: When::AsUsual,
    })])
    .card();
