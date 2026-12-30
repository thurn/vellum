// Generated from the card store by `just card header`: notes go below the end marker.
//! Metathran Elite {1}{U}{U}
//! Creature — Metathran Soldier, 2/3
//!
//! This creature can't be blocked as long as it's enchanted.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetathranElite
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })
    .only_if(&Condition::Is(
        Objects::This,
        Filter::Enchanted { ours: false },
    ))])
    .card();
